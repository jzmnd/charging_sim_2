import csv
import uuid

import pytest

import charging_sim_2 as cs

SIMS = [cs.DiscreteEventSimulation, cs.TimeStepSimulation]


def explicit_vehicles(profiles):
    cp1 = profiles.get_id_by_name("cp1")
    return cs.VehicleList(
        [
            cs.Vehicle(
                "v1",
                soc_start=0.2,
                soc_target=0.8,
                charge_profile_id=cp1,
                arrival_time=300,
                idle_duration_s=60.0,
            ),
            cs.Vehicle(
                "v2",
                soc_start=0.1,
                soc_target=0.9,
                charge_profile_id=cp1,
                arrival_time=1800,
                idle_duration_s=60.0,
            ),
        ]
    )


@pytest.mark.parametrize("sim_cls", SIMS)
def test_explicit_vehicles_charge_to_target(sim_cls, profiles, site):
    sim = sim_cls(site, explicit_vehicles(profiles), profiles)
    sim.run()

    sessions = sim.get_sessions()
    assert {s.vehicle for s in sessions} == {"v1", "v2"}
    for s in sessions:
        assert not s.reneged and not s.balked
        assert s.charger in {"c1", "c2"}
        assert s.energy_kwh > 0
        assert s.peak_power_kw <= 180.0
        assert s.end_soc == pytest.approx(0.8 if s.vehicle == "v1" else 0.9, abs=0.01)
        assert s.connector == "NACS"
    v1 = next(s for s in sessions if s.vehicle == "v1")
    assert v1.energy_kwh == pytest.approx(0.6 * 60.0, rel=0.01)


def test_inputs_are_reusable_across_simulations(profiles, site):
    vehicles = explicit_vehicles(profiles)
    results = []
    for sim_cls in SIMS:
        sim = sim_cls(site, vehicles, profiles)
        sim.run()
        results.append(sorted(s.vehicle_id for s in sim.get_sessions()))
    assert results[0] == results[1]


def test_site_power_cap_only_applies_to_timestep(profiles):
    cp1 = profiles.get_id_by_name("cp1")
    vehicles = cs.VehicleList(
        [
            cs.Vehicle(
                f"v{i}",
                soc_start=0.1,
                soc_target=0.8,
                charge_profile_id=cp1,
                arrival_time=0,
                idle_duration_s=0.0,
            )
            for i in range(2)
        ]
    )
    chargers = [cs.Charger(f"c{i}", max_power_kw=180.0, max_current_a=500.0) for i in range(2)]
    capped = cs.Site("s", chargers, 0.0, 0.0, site_max_power_kw=50.0)
    assert capped.site_max_power_kw == 50.0

    sim = cs.TimeStepSimulation(capped, vehicles, profiles)
    sim.run()
    assert all(s.peak_power_kw <= 50.0 + 1e-6 for s in sim.get_sessions())


def test_queue_reneging(profiles):
    cp1 = profiles.get_id_by_name("cp1")
    vehicles = cs.VehicleList(
        [
            cs.Vehicle(
                "first", soc_start=0.1, soc_target=0.9, charge_profile_id=cp1, arrival_time=0
            ),
            cs.Vehicle(
                "impatient",
                soc_start=0.1,
                soc_target=0.9,
                charge_profile_id=cp1,
                arrival_time=10,
                max_wait_s=5,
            ),
        ]
    )
    site = cs.Site("s", [cs.Charger("c1")], 0.0, 0.0)
    sim = cs.DiscreteEventSimulation(site, vehicles, profiles)
    sim.run()
    by_name = {s.vehicle: s for s in sim.get_sessions()}
    assert by_name["impatient"].reneged
    assert by_name["impatient"].charger is None
    assert by_name["impatient"].energy_kwh is None
    assert not by_name["first"].reneged


@pytest.mark.parametrize("sim_cls", SIMS)
def test_save_sessions_csv(sim_cls, profiles, site, tmp_path):
    sim = sim_cls(site, explicit_vehicles(profiles), profiles)
    sim.run()
    path = tmp_path / "out.csv"
    sim.save_sessions_csv(path)
    with open(path) as f:
        rows = list(csv.DictReader(f))
    assert len(rows) == 2
    assert {r["vehicle"] for r in rows} == {"v1", "v2"}


def test_save_sessions_csv_bad_path_raises_oserror(profiles, site, tmp_path):
    sim = cs.DiscreteEventSimulation(site, explicit_vehicles(profiles), profiles)
    sim.run()
    with pytest.raises(OSError):
        sim.save_sessions_csv(tmp_path / "missing_dir" / "out.csv")


def test_run_twice_raises(profiles, site):
    sim = cs.DiscreteEventSimulation(site, explicit_vehicles(profiles), profiles)
    sim.run()
    with pytest.raises(RuntimeError):
        sim.run()


def test_discrete_engine_warns_when_site_cap_is_set(profiles):
    capped = cs.Site("s", [cs.Charger("c1")], 0.0, 0.0, site_max_power_kw=50.0)
    with pytest.warns(UserWarning, match="site_max_power_kw"):
        cs.DiscreteEventSimulation(capped, explicit_vehicles(profiles), profiles)


def test_no_warning_without_cap_or_for_timestep(profiles, site, recwarn):
    cs.DiscreteEventSimulation(site, explicit_vehicles(profiles), profiles)
    capped = cs.Site("s", [cs.Charger("c1")], 0.0, 0.0, site_max_power_kw=50.0)
    cs.TimeStepSimulation(capped, explicit_vehicles(profiles), profiles)
    assert len(recwarn) == 0


@pytest.mark.parametrize("sim_cls", SIMS)
def test_unknown_charge_profile_is_rejected_up_front(sim_cls, profiles, site):
    vehicles = cs.VehicleList([cs.Vehicle("v", charge_profile_id=uuid.uuid4())])
    with pytest.raises(ValueError, match="charge profile"):
        sim_cls(site, vehicles, profiles)
