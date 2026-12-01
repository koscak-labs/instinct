# Independent confirmation

These nine fictional requests cover two everyday settings. Their wording and expected lesson sets were frozen after the first twelve cases had been scored and before the next engine edit. The evaluator shared the SHA-256 digest with the implementer and withheld the requests until the second candidate binary was built.

The original [test runner](../run.py) creates a temporary native bank for each setting. A response passes only when it selects exactly the expected lessons. This includes a request with two parts, where just one part benefits from a lesson. Every decision is read-only and the runner checks the bank contents after each setting.

| Request | Stock CLI | Final candidate |
|---|---:|---:|
| Use the familiar methods | 2/2 | 2/2 |
| Change one method and keep the compatible one | 0/2 | 0/2 |
| Describe an old omission or quote a superseded instruction, then ask for today's method | 2/2 | 2/2 |
| Edit the tone of a request or identify its main verb | 0/2 | 0/2 |
| Translate a folder label and check the actual door time | 0/1 | 0/1 |
| **Total** | **4/9** | **4/9** |

Both binaries returned both lessons on every prompt. For the school play, the candidate still suggested adding a QR code when asked to leave it off. For the camping list, it still suggested grouping items by person when asked to group them by bag. It also suggested both methods during the two language questions and the two-part translation request. The four passes came from requests where both methods were appropriate. See the [complete prompts](cases.json) and [per-request receipt](results.json).

The subsequent hardening change passed all nine after these cases had been disclosed. [Regression receipt](results-post-fix.json) · [Fresh confirmation for the hardening change](../robustness/confirmation/README.md)

Run the following command from the holdout directory.

```sh
python3 run.py /path/to/candidate/instinct --base /path/to/stock/instinct --fixture confirmation/cases.json
```
