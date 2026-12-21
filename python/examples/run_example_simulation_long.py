"""Python port of examples/run_example_simulation_long.rs (and the _ts_ variant).

python examples/run_example_simulation_long.py [--engine discrete|timestep]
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
tod_weights = [
    0.0,
    0.0,
    0.05,
    0.05,
    0.1,
    0.1,
    0.15,
    0.25,
    0.3,
    0.35,
    0.4,
    0.4,
    0.35,
    0.35,
    0.4,
    0.45,
    0.5,
    0.55,
    0.6,
    0.5,
    0.4,
    0.3,
    0.2,
    0.1,
]
dow_weights = [0.95, 0.8, 0.8, 0.75, 0.8, 0.85, 1.0]
arrivals = cs.ArrivalSampler(tod_weights, dow_weights, 23.4).sample(365)

vehicles = cs.VehicleSampler(
    charge_profile_ids=charge_profiles.all_ids(),
    charge_profile_weights=[0.4, 0.6],
).sample(arrivals)

chargers = [cs.Charger(f"c{i}", max_power_kw=180.0, max_current_a=500.0) for i in (1, 2)]
site = cs.Site("s1", chargers, 37.7893, -122.4014)

simulation = Simulation(site, vehicles, charge_profiles)
simulation.run()

out = REPO_ROOT / "outputs"
out.mkdir(exist_ok=True)
simulation.save_sessions_csv(out / "example_simulation_long_output_py.csv")
