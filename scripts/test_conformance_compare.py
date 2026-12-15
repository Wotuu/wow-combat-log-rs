"""Tests for conformance-compare.py: python3 -m unittest discover -s scripts -p 'test_*.py'"""

import importlib.util
import json
import os
import tempfile
import unittest
import unittest.mock

_spec = importlib.util.spec_from_file_location(
    "conformance_compare", os.path.join(os.path.dirname(__file__), "conformance-compare.py"))
compare_module = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(compare_module)


class DifferingKeysTest(unittest.TestCase):
    def test_differing_keys_given_one_changed_field_returns_only_that_key(self):
        # Arrange
        php = {"event": "UnitDied", "getEventName": "UNIT_DIED", "getGenericData": {"class": "GenericDataAll", "getSourceName": "a", "getDestName": "b"}}
        rust = {"event": "UnitDied", "getEventName": "UNIT_DIED", "getGenericData": {"class": "GenericDataAll", "getSourceName": "a", "getDestName": "c"}}

        # Act
        keys = compare_module.differing_keys(php, rust)

        # Assert
        self.assertEqual(keys, ["getGenericData.getDestName"])

    def test_differing_keys_given_added_and_removed_keys_returns_them(self):
        # Arrange
        php = {"event": "UnitDied", "getA": 1, "getB": 2}
        rust = {"event": "UnitDied", "getA": 1, "getC": 2}

        # Act
        keys = compare_module.differing_keys(php, rust)

        # Assert
        self.assertEqual(keys, ["{php only}.getB", "{rust only}.getC"])

    def test_differing_keys_given_int_and_float_returns_the_key(self):
        # Arrange
        php = {"event": "MapChange", "getXMax": 1, "getXMin": 2}
        rust = {"event": "MapChange", "getXMax": 1.0, "getXMin": 2}

        # Act
        keys = compare_module.differing_keys(php, rust)

        # Assert
        self.assertEqual(keys, ["getXMax"])


class CompareTest(unittest.TestCase):
    def test_compare_given_one_differing_field_counts_only_that_key(self):
        # Arrange
        php_line = '{"event":"ZoneChange","getZoneId":1,"getZoneName":"a"}\n'
        rust_line = '{"event":"ZoneChange","getZoneId":1,"getZoneName":"b"}\n'
        with tempfile.TemporaryDirectory() as directory:
            php_path, rust_path = os.path.join(directory, "php"), os.path.join(directory, "rust")
            with open(php_path, "w") as php_file:
                php_file.write(php_line * 2)
            with open(rust_path, "w") as rust_file:
                rust_file.write(php_line + rust_line)

            # Act
            with unittest.mock.patch("builtins.print") as printed:
                compare_module.compare(php_path, rust_path)

        # Assert
        report = json.loads(printed.call_args.args[0])
        self.assertEqual(report, {"lines": 2, "differing": 1, "kinds": {"ZoneChange getZoneName": 1}})


if __name__ == "__main__":
    unittest.main()
