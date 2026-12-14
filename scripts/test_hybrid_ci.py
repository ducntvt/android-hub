import subprocess
import unittest
from unittest.mock import patch

import hybrid_ci as ci


def status(state, owner='ducntvt'):
    return [{'context': ci.CONTEXT, 'creator': {'login': owner}, 'state': state}]


@patch.object(ci.time, 'sleep')
@patch.object(ci, 'api')
class HybridTests(unittest.TestCase):
    def test_honors_owner_only(self, api, sleep):
        api.side_effect = [status('success', 'contributor'), status('pending'), status('success')]
        self.assertEqual(ci.route('sha'), 'trusted')
        self.assertEqual(sleep.call_count, 2)

    def test_failure_does_not_bypass_checks(self, api, sleep):
        api.return_value = status('failure')
        with self.assertRaises(ValueError):
            ci.route('sha')

    def test_missing_or_unavailable_uses_hosted(self, api, sleep):
        api.return_value = []
        self.assertEqual(ci.route('sha'), 'hosted')
        api.side_effect = subprocess.TimeoutExpired('gh', 30)
        self.assertEqual(ci.route('sha'), 'hosted')

    def test_refuse_wrong_main(self, api, sleep):
        api.return_value = {'object': {'sha': 'b' * 40}}
        with self.assertRaises(ValueError):
            ci.release_checks('a' * 40)
        self.assertEqual(api.call_count, 1)

    @patch.object(ci.subprocess, 'run')
    def test_local_checks_run_for_verified_sha(self, run, api, sleep):
        sha = 'a' * 40
        api.side_effect = [{'object': {'sha': sha}}, {}, {}]
        ci.release_checks(sha)
        self.assertEqual(run.call_args.args[0], ['bash', 'scripts/mac-ci.sh', sha])
        self.assertIn('state=pending', api.call_args_list[1].args)
        self.assertIn('state=success', api.call_args.args)

    @patch.object(ci.subprocess, 'run')
    def test_failure_stops_release(self, run, api, sleep):
        sha = 'a' * 40
        api.side_effect = [{'object': {'sha': sha}}, {}, {}]
        run.side_effect = subprocess.CalledProcessError(1, 'mac-ci')
        with self.assertRaises(subprocess.CalledProcessError):
            ci.release_checks(sha)
        self.assertIn('state=failure', api.call_args.args)

    @patch.object(ci.subprocess, 'run')
    def test_status_denied_falls_back_before_start(self, run, api, sleep):
        api.side_effect = [{'object': {'sha': 'a' * 40}}, subprocess.CalledProcessError(1, 'gh')]
        ci.release_checks('a' * 40)
        run.assert_not_called()
