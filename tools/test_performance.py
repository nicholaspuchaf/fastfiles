"""Valida os cálculos sem medir a velocidade da máquina que roda os testes."""
import unittest
from unittest.mock import patch

from performance import readings, regressions, ui_metrics


class MeasurementTests(unittest.TestCase):
    def test_warmup_is_excluded(self):
        header = "rodada,itens,primeiro_lote_ms,total_ms\n"
        rows = [f"{n},100,0.1,{n or 999}" for n in range(12)]
        with patch("performance.run", return_value=header + "\n".join(rows)):
            metrics, _ = readings(None, None, 100)
            self.assertEqual(metrics["read_100_ms"], 6)
        for bad in [rows[:-1], rows[::-1], rows[:-1] + ["11,100,7,1"]]:
            with patch("performance.run", return_value=header + "\n".join(bad)):
                with self.assertRaises(ValueError):
                    readings(None, None, 100)

    def test_percentiles_keep_outliers_visible(self):
        raw = dict(window_ms=90, first_items_ms=111, idle_cpu_pct=.2, rss_mib=90,
                   scroll_ms=list(range(1, 121)), filter_ms=[4] * 24, handler_ms=[.2] * 24)
        metrics = ui_metrics(raw)
        self.assertEqual(metrics["scroll_p50_ms"], 60.5)
        self.assertEqual(metrics["scroll_p95_ms"], 114)
        self.assertEqual(metrics["scroll_max_ms"], 120)
        raw["handler_ms"][5] = float("nan")
        with self.assertRaises(ValueError):
            ui_metrics(raw)

    def test_regression_threshold(self):
        baseline = {"read_100000_ms": 100, "idle_cpu_pct": .05}
        self.assertFalse(regressions(dict(read_100000_ms=124, idle_cpu_pct=.15), baseline, .25))
        self.assertEqual(len(regressions(dict(read_100000_ms=126, idle_cpu_pct=.15), baseline, .25)), 1)
        with self.assertRaises(ValueError):
            regressions({}, baseline, .25)


if __name__ == "__main__":
    unittest.main()
