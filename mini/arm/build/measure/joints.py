"""Which joint sits on which motor: name, CAN id, motor type, sign and zero offset, from joints.json.

q_model = sign * q_motor + offset. joints.example.json is only for the simulated bus, not the mini's map.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def load_map(path=None):
    path = path or os.environ.get('LYMB_JOINTS') or os.path.join(HERE, 'joints.json')
    if os.environ.get('LYMB_SIM') and not os.path.exists(path):
        path = os.path.join(HERE, 'joints.example.json')
    with open(path) as f:
        return json.load(f)


def to_model(jm, j, q_motor):
    return jm[j]['sign'] * q_motor + jm[j]['offset']


def to_motor(jm, j, q_model):
    return (q_model - jm[j]['offset']) / jm[j]['sign']
