# Full battle detail only near the player

Decided 27 December 2026.

On the ground around the player, every soldier is simulated. All other fighting uses simplified math on whole units. Simulating every soldier everywhere would cost far more to run, and the player would see almost none of it.

**Changed 28 December 2026:** the first-person view shows the neighbors too, so every soldier within about 1 km of the player is simulated, on both sides. Up to four other fights at once cost about a millisecond in each step.

## Consequences

- The two methods must give similar results. Otherwise the Post a player picks would change who wins.
- A property test runs the same fights through both methods across many random seeds and compares wins and losses. Any change to combat rules has to pass it.
- When the player is Division General, every fight uses the simplified math, including the platoon's.
