---
type: result
summary: "If each round of approximate policy mirror descent ends close enough to its target, the reward gap falls as one over the number of rounds, and on most prompts a best response stays at least half as likely as in the base model."
rigor: proved
kind: theorem
provenance: published
source: "[[huang2026theory]]"
locator: "Theorem 3.1"
assumes: ["[[Approximate policy mirror descent]]", "[[Each inner loop meets the KL tolerance of approximate policy mirror descent]]"]
independent-of: [data, target, architecture, initialization, regime]
excludes: ["[[Coverage collapse]]"]
quantity: ["[[Response coverage of a policy]]"]
about: ["[[Diversity under reward optimization]]", "[[Convergence of policy gradient methods]]"]
review: draft
---

Let $\mathbb{P}_0 = \mathbb{P}_{\mathrm{base}}, \mathbb{P}_1, \dots, \mathbb{P}_T$ be the policies after the $T$ rounds of [[approximate policy mirror descent]] with any penalty weight $\beta > 0$, and let [[Each inner loop meets the KL tolerance of approximate policy mirror descent|each inner loop come within the stated KL tolerance of its target]]. Let $J^\star$ be the highest expected reward of any policy. Then, for every distribution of prompts, every reward function with values between $0$ and some bound, and every class of policies,

$$J^\star - J(\mathbb{P}_T) \le \frac{\beta \log\bigl(2\,C(\mathbb{P}_{\mathrm{base}})\bigr)}{T},$$

and with probability at least $1 - 1/(2\sqrt{1+\log T})$ over the draw of the prompt $x$,

$$\mathbb{P}_t(\mathcal{Z}^\star(x) \mid x) \ge \frac{1}{2}\, \mathbb{P}_{\mathrm{base}}(\mathcal{Z}^\star(x) \mid x) \qquad \text{for all } 0 \le t \le T.$$

On those prompts there is no [[coverage collapse]] after any round: a best response is never given less than half as often as by the base model. $C(\mathbb{P}_{\mathrm{base}})$ is the [[response coverage of a policy|response coverage]] of the base model.

```quote
Then the final policy converges at the mirror descent rate, [...] and all policies preserve coverage: with probability at least $1-\frac{1}{2\sqrt{\log(eT)}}$ over $x\sim\mu$, [...] where $\mathcal{Y}^{\star}_{x}$ is the set of optimal responses for the prompt $x$
```

> [!notation]
> - $J^\star$ — the highest expected reward that any policy can have.

## Proof

The source proves it in Appendix D.2, from a bound for arbitrary errors of the inner loops (Theorem D.1). The target of a round never gives the best responses less than the current policy does. An inner loop that misses its target by a small divergence can lower the square root of their probability by at most the square root of that divergence. Summed over all rounds the loss stays below the stated factor on most prompts, by Markov's inequality.

## Remarks

- **What is covered.** The theorem counts rounds and not gradient steps. The number of rounds $T$ is arbitrary but has to be fixed in advance, because the tolerance depends on it. The bound on the best responses holds for the policies between rounds, and not for the iterates inside an inner loop. Whether an inner loop meets the tolerance, and in how many steps, is left open. [[Policy gradient with reference resets needs polynomially many steps on softmax policies over fixed features]] settles it for one algorithm in one class of policies.
- **It is a guarantee for most prompts.** The share of prompts that may be lost, $1/(2\sqrt{1+\log T})$, is $0.21$ for $T=100$ and $0.18$ for $T=1000$. With a single prompt it is below one, so that prompt is not lost. On the exceptional prompts nothing is proved about the best responses, so the theorem does not bound the response coverage $C(\mathbb{P}_t)$ itself, which is an average over all prompts.
- **It protects the best responses together.** If several responses share the highest reward, the bound is on the sum of their probabilities and says nothing about each. With exact inner loops their ratios would not change at all; with approximate ones the theorem leaves them open.
- **It does not depend on the strength of the penalty.** Any $\beta$ will do. A strong penalty makes the target of a round easier to reach and needs proportionally more rounds.
- The rate is that of exact mirror descent, for which the source gives $\beta \log C(\mathbb{P}_{\mathrm{base}})/T$, but for the factor $2$ inside the logarithm. The source writes $1/\beta$ as `η`.
