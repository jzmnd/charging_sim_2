"""Python port of examples/run_example_simulation.rs (and the _ts_ variant).

python examples/run_example_simulation.py [--engine discrete|timestep]
"""

from pathlib import Path

from _common import parse_engine

import charging_sim_2 as cs

REPO_ROOT = Path(__file__).resolve().parents[2]

Simulation = parse_engine()

charge_profiles = cs.ChargeProfileList(
    [
        cs.ChargeProfile.from_file(
            "cp1", REPO_ROOT / "data" / "example_charge_profile_1.csv", 60.0
        ),
        cs.ChargeProfile.from_file(
            "cp2", REPO_ROOT / "data" / "example_charge_profile_2.csv", 75.0
        ),
    ]
)

vehicles = cs.VehicleList(
    [
        cs.Vehicle(
            "v1",
            soc_start=0.2,
            soc_target=0.8,
            charge_profile_id=charge_profiles.get_id_by_name("cp1"),
            arrival_time=5 * 60,
        ),
        cs.Vehicle(
            "v2",
            soc_start=0.1,
            soc_target=0.9,
            charge_profile_ids=charge_profiles.all_ids(),
            arrival_time=30 * 60,
            idle_duration_s=1.0 * 60.0,
        ),
        cs.Vehicle(
            "v3",
            soc_start=0.15,
            soc_target=0.5,
            charge_profile_ids=charge_profiles.all_ids(),
            arrival_time=30 * 60,
            idle_duration_s=3.0 * 60.0,
        ),
        cs.Vehicle(
            "v4",
            soc_start=0.5,
            soc_target=0.95,
            charge_profile_id=charge_profiles.get_id_by_name("cp1"),
            arrival_time=35 * 60,
        ),
        cs.Vehicle(
            "v5",
            soc_start=0.25,
            soc_target=0.65,
            charge_profile_id=charge_profiles.get_id_by_name("cp2"),
            arrival_time=50 * 60,
            idle_duration_s=1.0 * 60.0,
            max_wait_s=600,
        ),
        cs.Vehicle(
            "v6",
            charge_profile_id=charge_profiles.get_id_by_name("cp1"),
            arrival_time=52 * 60,
            idle_duration_s=2.0 * 60.0,
        ),
    ]
)

chargers = [cs.Charger(f"c{i}", max_power_kw=180.0, max_current_a=500.0) for i in (1, 2)]
site = cs.Site("s1", chargers, 37.7893, -122.4014)

simulation = Simulation(site, vehicles, charge_profiles)
simulation.run()

for session in simulation.get_sessions():
    print(session)

out = REPO_ROOT / "outputs"
out.mkdir(exist_ok=True)
simulation.save_sessions_csv(out / "example_simulation_output_py.csv")
