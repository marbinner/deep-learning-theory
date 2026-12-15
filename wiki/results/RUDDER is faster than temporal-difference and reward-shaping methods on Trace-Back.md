---
type: result
summary: On the Trace-Back grid task, where only the first two of twenty actions matter and the reward arrives at the end, RUDDER learns faster than temporal-difference, SARSA and reward-shaping methods over 100 trials.
rigor: empirical
provenance: published
source: "[[arjona2019rudder]]"
locator: "Section 4 and Figure 1(III)"
assumes: []
uses: ["[[Delayed reinforcement]]"]
models: []
architectures: []
unreported: [initialization]
review: draft
---

On the Trace-Back task, the agent moves on a $15\times15$ grid for $T=20$ steps per episode. Moving up at $t=1$ and right at $t=2$ gives an immediate reward of $-50$ at $t=2$ and a delayed reward of $150$ at the end $t=20$, for a return of $100$; any other policy gets only an immediate reward of $50$ at $t=2$. For $t\le2$ transitions are deterministic, and for $t>2$ transitions are uniformly distributed and independent of the action, so actions at $t>2$ do not affect the return: the delayed reinforcement is produced by only the first two of twenty decisions. RUDDER is significantly faster than eligibility-trace temporal-difference and SARSA methods and potential-based reward shaping, with p-values below 10 to the power -17.

```quote
(III) Trace-Back
shows problems of potential-based reward shaping methods
with delayed rewards.
[...]
The agent can move in a 15$\times$15 grid
to the 4 adjacent positions as long as it remains on the grid.
Starting at $(7,7)$, the number of moves per episode is $T=20$.
The optimal policy moves the agent up in $t=1$ and
right in $t=2$,
which gives immediate reward of $-50$ at $t=2$,
and a delayed reward of 150 at the end $t=20=T$.
Therefore, the optimal return is 100.
For any other policy,
the agent receives only an immediate reward of 50 at $t=2$.
For $t\leqslant 2$, state transitions are deterministic, while
for $t>2$ they are uniformly distributed and
independent of the actions.
Thus, the return does not depend on actions at $t>2$.
[...]
RUDDER is significantly faster than all other methods
with $p$-values $<10^{-17}$.
Figure 1(III) shows the
learning times averaged over 100 trials.
RUDDER is exponentially faster than
all other methods and significantly outperforms them.
```

> [!notation]
> - $T$ — the number of moves in an episode.
> - $\varepsilon$ — the exploration probability of the epsilon-greedy policy.
> - $Q$ — the action-value table estimated by the methods.

## Method

The source runs 100 trials per method on the fixed $15\times15$ Trace-Back grid with $T=20$. The learning time is the number of episodes needed to reach $90\%$ of the maximal expected return; methods use a tabular $Q$-table and an $\varepsilon$-greedy policy with $\varepsilon=0.2$, with $\lambda_{\mathrm{tr}}=0.9$ for eligibility traces. RUDDER uses an LSTM without output and forget gates, and the paper reports a Wilcoxon signed-rank test between RUDDER's learning time and each other method, obtaining p-values below 10 to the power -17 ([[arjona2019rudder]], Section 4 and Appendix A4.1.3).

## Remarks

- The comparison is on a single fixed 20-step task with two relevant actions and a known reward-redistribution method; it does not vary the number of irrelevant decisions independently and does not report samples to identify the remote action as a function of that number.
- The source reports the Table A1/A2 results for several delay values in the appendix; the main claim is the significant and exponential-looking speedup on Trace-Back ([[arjona2019rudder]], Section 4 and Appendix A4.1.3).
