# tools/

Laptop-side Python. Nothing here runs in the car.

| Job | How |
|-----|-----|
| Desk development without the car | `ELM327-emulator` pretends to be an ELM327 plugged into a car |
| Probing the real ECU | `python-OBD` (`obd` on PyPI), e.g. for supported PIDs and hidden Toyota values (phase 2) |
| Drive-log graphs and baselines | scripts to come once the deck writes CSV logs |

Setup (once):

```
python -m venv .venv
.venv\Scripts\activate
pip install -r requirements.txt
```
