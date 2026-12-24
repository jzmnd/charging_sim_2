from pathlib import Path

import pytest

import charging_sim_2 as cs

DATA = Path(__file__).resolve().parents[2] / "data"


@pytest.fixture
def profiles() -> cs.ChargeProfileList:
    return cs.ChargeProfileList(
        [
            cs.ChargeProfile.from_file("cp1", DATA / "example_charge_profile_1.csv", 60.0),
            cs.ChargeProfile.from_file("cp2", DATA / "example_charge_profile_2.csv", 75.0),
        ]
    )


@pytest.fixture
def site() -> cs.Site:
    chargers = [cs.Charger(f"c{i}", max_power_kw=180.0, max_current_a=500.0) for i in (1, 2)]
    return cs.Site("s1", chargers, 37.7893, -122.4014)
