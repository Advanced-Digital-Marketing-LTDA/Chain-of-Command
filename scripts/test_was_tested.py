#!/usr/bin/env python3
"""What counts as proof that a commit was tested, over generated runs."""
import unittest

from hypothesis import given, strategies as st

import was_tested

trees = st.text("0123456789abcdef", min_size=40, max_size=40)
bad = st.sampled_from(["failure", "cancelled", "skipped", "timed_out", None])
others = st.lists(st.sampled_from(["changed-code", "mutation-tests", "mutation-tests / part (3)"]), max_size=4)


@st.composite
def proofs(draw):
    """A run in which every check passed, some of them split over several jobs."""
    jobs = [{"name": f"{name} ({part})", "conclusion": "success"}
            for name in was_tested.NEEDED for part in range(draw(st.integers(1, 3)))]
    # Whatever else ran is judged by one of those.
    jobs += [{"name": name, "conclusion": draw(st.sampled_from(["success", "skipped"]))} for name in draw(others)]
    return draw(trees), {"status": "completed", "conclusion": "success"}, draw(st.permutations(jobs))


class Problems(unittest.TestCase):
    @given(proofs())
    def test_code_that_passed_every_check_is_proven(self, proof):
        tree, run, jobs = proof
        self.assertEqual(was_tested.problems(tree, {tree}, run, jobs), [])

    @given(proofs(), st.sets(trees))
    def test_other_code_than_was_tested_is_never_proven(self, proof, others):
        tree, run, jobs = proof
        self.assertNotEqual(was_tested.problems(tree, others - {tree}, run, jobs), [])
        self.assertEqual(was_tested.problems(tree, others | {tree}, run, jobs), [])

    @given(proofs(), st.data())
    def test_a_check_that_did_not_pass_or_never_ran_is_named(self, proof, data):
        tree, run, jobs = proof
        needed = data.draw(st.sampled_from(was_tested.NEEDED))
        its = [index for index, job in enumerate(jobs) if job["name"].startswith(needed + " ")]
        if data.draw(st.booleans()):
            jobs = [job for index, job in enumerate(jobs) if index not in its]
        else:
            broken = data.draw(st.sampled_from(its))
            jobs = [{**job, "conclusion": data.draw(bad)} if index == broken else job for index, job in enumerate(jobs)]
        found = was_tested.problems(tree, {tree}, run, jobs)
        self.assertEqual(len(found), 1)
        self.assertIn(needed, found[0])

    @given(proofs(), bad, st.sampled_from(["queued", "in_progress"]))
    def test_a_run_that_is_missing_unfinished_or_failed_proves_nothing(self, proof, conclusion, status):
        tree, _, jobs = proof
        for run in (None, {"status": status, "conclusion": None}, {"status": "completed", "conclusion": conclusion}):
            self.assertNotEqual(was_tested.problems(tree, {tree}, run, jobs), [])


if __name__ == "__main__":
    unittest.main()
