---
type: assumption
summary: The step sizes of the run of stochastic AdamW are constant, all equal to the step-size bound, and the step-size bound falls to zero.
axis: regime
source: "[[wang2026residence]]"
locator: "Section 4.3, Example 2; Section 3.1, the discussion after Theorem 1"
review: draft
---

The run of [[AdamW]] takes **constant steps**: every step size equals the step-size bound,

$$h_n = \eta \quad \text{for every } n, \qquad \eta \downarrow 0 .$$

The schedule assumption [[AdamW is run with a fixed small step size and an independent draw at every step]] allows constant steps and nonmonotone ones; this note states the constant-step regime the source's results are read in: the bound $\eta$ falls to zero, and the statements are about what happens as it does.

```quote
The residence bounds allow constant steps; convergence additionally
requires Assumption 3.
```

## Remarks

- The source's residence result holds at constant steps, as its statement after Theorem 1 says; its convergence side needs in addition the step powers to be summable, which constant steps do not give, so the convergence result of the source reads at steps that fall, with summable powers.
- The escape construction of the source's Example 2 and the sharpness example both take constant steps and let the bound fall, which is the regime this note states.