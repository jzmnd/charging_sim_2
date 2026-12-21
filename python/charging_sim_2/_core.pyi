from collections.abc import Sequence
from os import PathLike
from typing import Literal
from uuid import UUID

Connector = Literal["CCS1", "CCS2", "CHAdeMO", "GB-T", "NACS"]

class ChargeProfile:
    def __init__(
        self,
        name: str,
        data: Sequence[tuple[float, float]],
        battery_capacity_kwh: float,
    ) -> None: ...
    @staticmethod
    def from_file(
        name: str, path: str | PathLike[str], battery_capacity_kwh: float
    ) -> ChargeProfile: ...
    @property
    def id(self) -> UUID: ...
    @property
    def name(self) -> str: ...
    @property
    def battery_capacity_kwh(self) -> float: ...

class ChargeProfileList:
    def __init__(self, profiles: Sequence[ChargeProfile]) -> None: ...
    def get_id_by_name(self, name: str) -> UUID: ...
    def all_ids(self) -> list[UUID]: ...
    def __len__(self) -> int: ...

class Vehicle:
    def __init__(
        self,
        name: str,
        *,
        charge_profile_id: UUID | None = None,
        charge_profile_ids: Sequence[UUID] | None = None,
        charge_profile_weights: Sequence[float] | None = None,
        soc_start: float | None = None,
        soc_target: float | None = None,
        avg_start_soc: float | None = None,
        avg_target_soc: float | None = None,
        soc_kappa_start: float | None = None,
        soc_kappa_target: float | None = None,
        arrival_time: int = 0,
        idle_duration_s: float | None = None,
        avg_idle_duration_s: float | None = None,
        idle_duration_shape: float | None = None,
        max_wait_s: int | None = None,
        max_queue_length: int | None = None,
        connectors: Sequence[Connector] = (),
        seed: int | None = None,
    ) -> None: ...
    @property
    def id(self) -> UUID: ...
    @property
    def name(self) -> str: ...
    @property
    def soc_start(self) -> float: ...
    @property
    def soc_target(self) -> float: ...
    @property
    def charge_profile_id(self) -> UUID: ...
    @property
    def arrival_time(self) -> int: ...
    @property
    def idle_duration_s(self) -> float: ...
    @property
    def max_wait_s(self) -> int: ...
    @property
    def max_queue_length(self) -> int: ...
    @property
    def connectors(self) -> list[Connector]: ...

class VehicleList:
    def __init__(self, vehicles: Sequence[Vehicle]) -> None: ...
    def __len__(self) -> int: ...

class VehicleSampler:
    def __init__(
        self,
        *,
        charge_profile_id: UUID | None = None,
        charge_profile_ids: Sequence[UUID] | None = None,
        charge_profile_weights: Sequence[float] | None = None,
        soc_start: float | None = None,
        soc_target: float | None = None,
        avg_start_soc: float | None = None,
        avg_target_soc: float | None = None,
        soc_kappa_start: float | None = None,
        soc_kappa_target: float | None = None,
        idle_duration_s: float | None = None,
        avg_idle_duration_s: float | None = None,
        idle_duration_shape: float | None = None,
        max_wait_s: int | None = None,
        max_queue_length: int | None = None,
        connectors: Sequence[Connector] = (),
    ) -> None: ...
    def sample(
        self,
        arrival_times: Sequence[int],
        *,
        name_prefix: str = "v",
        seed: int | None = None,
    ) -> VehicleList: ...

class ArrivalSampler:
    def __init__(
        self,
        tod_weights: Sequence[float],
        dow_weights: Sequence[float],
        avg_sessions_per_day: float,
    ) -> None: ...
    def sample(self, num_days: int, *, seed: int | None = None) -> list[int]: ...

class Charger:
    def __init__(
        self,
        name: str,
        *,
        max_power_kw: float | None = None,
        max_current_a: float | None = None,
        voltage: float | None = None,
        connectors: Sequence[Connector] = (),
    ) -> None: ...
    @property
    def id(self) -> UUID: ...
    @property
    def name(self) -> str: ...
    @property
    def max_power_kw(self) -> float: ...
    @property
    def max_current_a(self) -> float: ...
    @property
    def voltage(self) -> float: ...
    @property
    def connectors(self) -> list[Connector]: ...

class Site:
    def __init__(
        self,
        name: str,
        chargers: Sequence[Charger],
        latitude: float,
        longitude: float,
        *,
        site_max_power_kw: float | None = None,
    ) -> None: ...
    @property
    def id(self) -> UUID: ...
    @property
    def name(self) -> str: ...
    @property
    def site_max_power_kw(self) -> float | None: ...
    def __len__(self) -> int: ...

class Session:
    vehicle: str
    vehicle_id: UUID
    charge_profile: str
    charge_profile_id: UUID
    charger: str | None
    charger_id: UUID | None
    connector: Connector | None
    arrival_time: int
    plugin_time: int | None
    unplug_time: int | None
    wait_duration_s: int
    reneged: bool
    balked: bool
    charge_duration_s: float | None
    idle_duration_s: float | None
    peak_power_kw: float | None
    energy_kwh: float | None
    start_soc: float
    end_soc: float | None

class _Simulation:
    def __init__(
        self, site: Site, vehicles: VehicleList, charge_profiles: ChargeProfileList
    ) -> None: ...
    def run(self) -> None:
        """Run once; raises RuntimeError if called again."""
        ...
    def get_sessions(self) -> list[Session]: ...
    def save_sessions_csv(self, path: str | PathLike[str]) -> None: ...

class DiscreteEventSimulation(_Simulation): ...
class TimeStepSimulation(_Simulation): ...
