# charging-sim-2 (Python bindings)

Python interface to the Rust `charging_sim_2` simulator. Python only sets up
the world (profiles, vehicles, chargers, site); all sampling and simulation
runs in Rust.

```bash
cd python
uv sync
uv run maturin develop --release
uv run pytest
uv run ruff check . && uv run ruff format --check .
uv run python examples/run_example_simulation.py --engine timestep
```

```python
import charging_sim_2 as cs

profiles = cs.ChargeProfileList(
    [cs.ChargeProfile.from_file("cp1", "../data/example_charge_profile_1.csv", 60.0)]
)
arrivals = cs.ArrivalSampler([1.0] * 24, [1.0] * 7, avg_sessions_per_day=20).sample(30, seed=1)
vehicles = cs.VehicleSampler(charge_profile_ids=profiles.all_ids()).sample(arrivals, seed=1)
site = cs.Site("s1", [cs.Charger("c1", max_power_kw=180.0)], 37.79, -122.40)

sim = cs.TimeStepSimulation(site, vehicles, profiles)
sim.run()
sim.get_sessions()
sim.save_sessions_csv("out.csv")
```

- Vehicle/charger parameters left unset are sampled; pass `seed=` for reproducibility.
- Inputs are copied into each simulation, so they can be reused across runs and engines.
- IDs are `uuid.UUID`; connectors are strings (`"CCS1"`, `"CCS2"`, `"CHAdeMO"`, `"GB-T"`, `"NACS"`).
- Errors: `ValueError` for bad input, `OSError` for file problems, `RuntimeError` for simulation failures.
