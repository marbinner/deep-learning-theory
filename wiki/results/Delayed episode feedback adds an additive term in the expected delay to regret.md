---
type: result
summary: For an optimistic model-based base algorithm with delayed episode feedback, lazy updating adds an expected-delay term to the immediate-feedback regret.
kind: theorem
rigor: proved
provenance: published
source: "[[howson2021optimism]]"
locator: "Theorem 2"
assumes: ["[[Feedback delays are independent and identically distributed with finite mean]]", "[[The exploration bonus bounds the estimation error]]"]
independent-of: [data, architecture, initialization]
uses: []
shows: []
quantity: []
models: []
architectures: []
review: draft
---

Consider an episodic finite-horizon MDP with known deterministic rewards bounded in $[0,1]$, horizon $H_{\mathrm{ep}}$, $S_{\mathrm{ep}}$ states, $A_{\mathrm{ep}}$ actions and $K_{\mathrm{ep}}\ge S_{\mathrm{ep}}A_{\mathrm{ep}}$ episodes, whose feedback delays satisfy [[Feedback delays are independent and identically distributed with finite mean]]. Let the base algorithm be an optimistic model-based algorithm satisfying [[The exploration bonus bounds the estimation error]], with immediate-feedback regret upper bound $\hat{\mathfrak{R}}_{\mathrm{base}}$. For any activity parameter $\alpha\ge1$, the lazy-updating meta-algorithm under delayed feedback has, with probability at least $1-\delta_{\mathrm{conf}}$, regret at most

$$\mathfrak{R}_{K_{\mathrm{ep}}} \lesssim \left(1+\frac{1}{\alpha}\right)\hat{\mathfrak{R}}_{\mathrm{base}} + \frac{H_{\mathrm{ep}}^2 S_{\mathrm{ep}} A_{\mathrm{ep}}\mathbb{E}[\tau]}{\log(1+1/\alpha)}.$$

The first term is the base algorithm's immediate-feedback regret inflated by a factor depending on the updating frequency; the second is an additive penalty proportional to the expected feedback delay, independent of the horizon's leading order.

```quote
#### Theorem 2 .

Let $K\geq SA$ and $\alpha\geq 1$. Under Assumption 1 and 2, with probability $1-\delta$, the regret of any model-based algorithm under delayed feedback is upper bounded by:

$\displaystyle\mathfrak{R}_{K}\lesssim\left(1+\frac{1}{\alpha}\right)\hat{\mathfrak{R}}_{K}(Base)+\frac{H^{2}SA\mathbb{E}[\tau]}{\log(1+\frac{1}{\alpha})}$

where $\hat{\mathfrak{R}}_{K}(Base)$ is an upper bound on the regret of the chosen base algorithm under immediate feedback.
```

> [!notation]
> - $\mathfrak{R}_{K_{\mathrm{ep}}}$ — the regret after $K_{\mathrm{ep}}$ episodes under delayed feedback.
> - $\hat{\mathfrak{R}}_{\mathrm{base}}$ — the immediate-feedback regret upper bound of the base algorithm.
> - $K_{\mathrm{ep}}$, $H_{\mathrm{ep}}$, $S_{\mathrm{ep}}$, $A_{\mathrm{ep}}$ — the numbers of episodes, steps per episode, states and actions; the source writes `K`, `H`, `S` and `A`.
> - $\alpha$ — the activity parameter controlling how often lazy updating updates its policy.
> - $\delta_{\mathrm{conf}}$ — the failure probability in the high-probability statement; the source writes `\delta`.

## Proof

The source proves the bound in Section 4.2 and Appendix A.4. Lazy updating waits until the observed feedback crosses a threshold controlled by $\alpha$, creating a simulated non-delayed environment for the base algorithm; the expected number of missing episodes due to delay is bounded in expectation by the delay parameter, giving the additive term, while Lemmas 4 and 5 control the exploration bonuses over updates ([[howson2021optimism]], Section 4.2).

## Remarks

- The source assumes from its setup that rewards are known, deterministic and bounded in $[0,1]$; its proof uses the bound to limit each episode's regret by $H_{\mathrm{ep}}$ ([[howson2021optimism]], Section 2 and Appendix A.4).
- The delay is a delay in receiving an episode's feedback, not the number of intervening decisions between a remote action and its reward; the states, actions and rewards of each episode are observed together when the episode's feedback arrives ([[howson2021optimism]], Section 3).
- The source also proves an analogous bound for active updating in Theorem 1, with the same additive dependence on expected delay and a different dependence on algorithm-specific constants ([[howson2021optimism]], Section 4.1).
- The paper reports experiments on delay distributions, not a lower bound showing that the expected-delay penalty is necessary ([[howson2021optimism]], Section 5).
