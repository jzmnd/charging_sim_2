import argparse

import charging_sim_2 as cs

SIM_CLASSES = {
    "discrete": cs.DiscreteEventSimulation,
    "timestep": cs.TimeStepSimulation,
}


def parse_engine() -> type:
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", choices=SIM_CLASSES, default="discrete")
    return SIM_CLASSES[parser.parse_args().engine]
