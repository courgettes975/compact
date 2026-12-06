import tempfile
from pathlib import Path

import pytest

import matrix


@pytest.mark.parametrize("sid", list(matrix.SCEN))
def test_fixture_and_oracle(sid):
    w = Path(tempfile.mkdtemp(prefix="rle_pt_"))
    r = matrix.evaluate(sid, w)
    assert r["fixture"] in ("PASS", "N/A"), r["detail"]
    assert r["engine"] in ("PASS", "NOT RUN"), r["engine_detail"]  # NOT RUN = non implémenté, jamais FAIL
