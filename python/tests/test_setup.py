import uuid

import pytest

import charging_sim_2 as cs

TOD = [1.0] * 24
DOW = [1.0] * 7


def test_charge_profile_from_data_and_lookup():
    p = cs.ChargeProfile("p", [(0.1, 100.0), (0.9, 50.0)], 60.0)
    plist = cs.ChargeProfileList([p])
    assert len(plist) == 1
    assert plist.get_id_by_name("p") == p.id == plist.all_ids()[0]
    assert isinstance(p.id, uuid.UUID)


def test_charge_profile_rejects_bad_data():
    with pytest.raises(ValueError):
        cs.ChargeProfile("p", [], 60.0)
    with pytest.raises(ValueError):
        cs.ChargeProfile("p", [(float("nan"), 1.0)], 60.0)


def test_charge_profile_missing_file_raises_oserror(tmp_path):
    with pytest.raises(OSError):
        cs.ChargeProfile.from_file("p", tmp_path / "nope.csv", 60.0)


def test_unknown_profile_name_raises_value_error(profiles):
    with pytest.raises(ValueError):
        profiles.get_id_by_name("nope")


def test_vehicle_requires_charge_profile():
    with pytest.raises(ValueError):
        cs.Vehicle("v")


def test_vehicle_explicit_values(profiles):
    cp = profiles.get_id_by_name("cp1")
    v = cs.Vehicle(
        "v",
        charge_profile_id=cp,
        soc_start=0.2,
        soc_target=0.8,
        arrival_time=42,
        connectors=["CCS2", "NACS"],
    )
    assert (v.soc_start, v.soc_target, v.arrival_time) == (0.2, 0.8, 42)
    assert v.connectors == ["CCS2", "NACS"]
    assert v.charge_profile_id == cp


def test_vehicle_sampled_values_are_seeded(profiles):
    ids = profiles.all_ids()
    a = cs.Vehicle("v", charge_profile_ids=ids, seed=1)
    b = cs.Vehicle("v", charge_profile_ids=ids, seed=1)
    assert 0 <= a.soc_start < a.soc_target <= 1
    assert (a.soc_start, a.soc_target, a.idle_duration_s) == (
        b.soc_start,
        b.soc_target,
        b.idle_duration_s,
    )


def test_unknown_connector_raises():
    with pytest.raises(ValueError):
        cs.Charger("c", connectors=["TYPE9"])


def test_invalid_coordinates_raise():
    with pytest.raises(ValueError):
        cs.Site("s", [cs.Charger("c")], 91.0, 0.0)


def test_arrival_sampler_is_sorted_and_seeded():
    sampler = cs.ArrivalSampler(TOD, DOW, 20.0)
    a = sampler.sample(30, seed=7)
    assert a == sampler.sample(30, seed=7)
    assert a == sorted(a) and a
    assert max(a) < 30 * 86400


def test_arrival_sampler_rejects_invalid_weights():
    with pytest.raises(ValueError):
        cs.ArrivalSampler([0.0] * 24, DOW, 20.0)
    with pytest.raises(ValueError):
        cs.ArrivalSampler(TOD, DOW, -1.0)


def test_vehicle_sampler_builds_one_vehicle_per_arrival(profiles):
    arrivals = cs.ArrivalSampler(TOD, DOW, 20.0).sample(5, seed=1)
    sampler = cs.VehicleSampler(
        charge_profile_ids=profiles.all_ids(), charge_profile_weights=[0.4, 0.6]
    )
    vehicles = sampler.sample(arrivals, seed=3)
    assert len(vehicles) == len(arrivals)


def test_vehicle_sampler_without_profile_raises():
    with pytest.raises(ValueError):
        cs.VehicleSampler().sample([0, 1])


def test_sampled_simulation_is_reproducible(profiles, site):
    def run(seed):
        arrivals = cs.ArrivalSampler(TOD, DOW, 15.0).sample(3, seed=seed)
        vehicles = cs.VehicleSampler(charge_profile_ids=profiles.all_ids()).sample(
            arrivals, seed=seed
        )
        sim = cs.TimeStepSimulation(site, vehicles, profiles)
        sim.run()
        return [(s.vehicle, s.charger, s.energy_kwh) for s in sim.get_sessions()]

    assert run(11) == run(11)


@pytest.mark.parametrize(
    "content",
    ["soc,power\nnan,50\n0.5,40\n", "soc,power\nabc,1\n", "soc,power\n", "soc,kw\n0.5,40\n"],
    ids=["nan", "non_numeric", "header_only", "missing_column"],
)
def test_charge_profile_from_file_rejects_bad_content(content, tmp_path):
    path = tmp_path / "bad.csv"
    path.write_text(content)
    with pytest.raises(ValueError):
        cs.ChargeProfile.from_file("p", path, 60.0)


def test_charge_profile_from_file_accepts_either_column_order(tmp_path):
    path = tmp_path / "ok.csv"
    path.write_text("power,soc\n100,0.1\n50,0.9\n")
    assert cs.ChargeProfile.from_file("p", path, 60.0).name == "p"


def test_site_rejects_duplicate_chargers():
    c = cs.Charger("c")
    with pytest.raises(ValueError, match="more than once"):
        cs.Site("s", [c, c], 0.0, 0.0)


@pytest.mark.parametrize(
    ("data", "capacity"),
    [
        ([(0.0, 0.0), (1.0, 0.0)], 60.0),
        ([(0.0, -1.0)], 60.0),
        ([(0.0, float("inf"))], 60.0),
        ([(1.5, 10.0)], 60.0),
        ([(0.0, 10.0)], 0.0),
    ],
    ids=["zero_power", "negative_power", "infinite_power", "soc_out_of_range", "zero_capacity"],
)
def test_charge_profile_rejects_out_of_range_values(data, capacity):
    with pytest.raises(ValueError):
        cs.ChargeProfile("p", data, capacity)


@pytest.mark.parametrize("field", ["max_power_kw", "max_current_a", "voltage"])
def test_charger_rejects_non_positive_values(field):
    with pytest.raises(ValueError, match=field):
        cs.Charger("c", **{field: 0.0})


def test_site_rejects_non_positive_power_cap():
    with pytest.raises(ValueError, match="site_max_power_kw"):
        cs.Site("s", [cs.Charger("c")], 0.0, 0.0, site_max_power_kw=0.0)


@pytest.mark.parametrize(
    "socs",
    [{"soc_start": -0.1}, {"soc_target": 80}, {"soc_start": 0.8, "soc_target": 0.2}],
    ids=["negative", "percentage", "start_above_target"],
)
def test_invalid_socs_are_rejected(socs, profiles):
    ids = profiles.all_ids()
    with pytest.raises(ValueError, match="soc_"):
        cs.Vehicle("v", charge_profile_ids=ids, **socs)
    with pytest.raises(ValueError, match="soc_"):
        cs.VehicleSampler(charge_profile_ids=ids, **socs).sample([0])


@pytest.mark.parametrize(
    "weights",
    [[1.0], [-1.0, 2.0], [0.0, 0.0], [float("nan"), 1.0]],
    ids=["wrong_length", "negative", "all_zero", "nan"],
)
def test_invalid_charge_profile_weights_are_rejected(weights, profiles):
    with pytest.raises(ValueError, match="charge_profile_weights"):
        cs.VehicleSampler(charge_profile_ids=profiles.all_ids(), charge_profile_weights=weights)


def test_weights_without_ids_are_rejected():
    with pytest.raises(ValueError, match="charge_profile_weights"):
        cs.VehicleSampler(charge_profile_weights=[1.0])


def test_vehicle_list_rejects_duplicate_vehicles(profiles):
    v = cs.Vehicle("v", charge_profile_ids=profiles.all_ids())
    with pytest.raises(ValueError, match="more than once"):
        cs.VehicleList([v, v])


def test_charge_profile_list_rejects_duplicate_profiles():
    p = cs.ChargeProfile("p", [(0.0, 10.0)], 60.0)
    with pytest.raises(ValueError, match="more than once"):
        cs.ChargeProfileList([p, p])


def test_unset_soc_is_sampled_around_the_given_one(profiles):
    ids = profiles.all_ids()
    for seed in range(20):
        high = cs.Vehicle("v", charge_profile_ids=ids, soc_start=0.95, seed=seed)
        assert high.soc_start == 0.95 < high.soc_target
        low = cs.Vehicle("v", charge_profile_ids=ids, soc_target=0.1, seed=seed)
        assert low.soc_start < low.soc_target == 0.1
