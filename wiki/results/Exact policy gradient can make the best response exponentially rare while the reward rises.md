---
type: result
summary: "In a constructed example with one prompt, exact policy gradient raises the reward while the best response becomes exponentially rare, with or without a KL penalty to the base model, and recovery takes exponentially many steps."
rigor: proved
kind: theorem
provenance: published
source: "[[huang2026theory]]"
locator: "Theorem 2.1; with constants, Theorem C.1"
assumes: ["[[One prompt with a near-optimal decoy response]]", "[[Base model that prefers the decoy response]]", "[[Tabular softmax policy over complete responses]]", "[[Exact policy gradient ascent at learning rate at most one fifth]]", "[[Expected reward with any KL penalty to the base model]]"]
independent-of: [regime]
shows: ["[[Coverage collapse]]"]
quantity: ["[[Response coverage of a policy]]"]
about: ["[[Diversity under reward optimization]]", "[[Convergence of policy gradient methods]]"]
review: draft
---

Take [[one prompt with a near-optimal decoy response]] for an accuracy $\varepsilon \in (0,1/64]$, and a [[Tabular softmax policy over complete responses|softmax policy with a free logit for each response]] that starts at a [[base model that prefers the decoy response]]. Train it on the [[Expected reward with any KL penalty to the base model|expected reward with a KL penalty to the base model of any weight]] $\beta \ge 0$, by [[Exact policy gradient ascent at learning rate at most one fifth|exact policy gradient at a constant learning rate]] $\eta \le 1/5$.

Suppose that the policy comes within $\varepsilon$ of the highest expected reward and stays there from step $\tau$ on. Then there is an earlier step $0 < t_{\mathrm{c}} < \tau$ at which the best response, which had probability $1/6$ at the start, has probability

$$\frac{1}{3}\exp\left(-\frac{1}{4\sqrt{\varepsilon}}\right) \le \mathbb{P}_{t_{\mathrm{c}}}(1) < 7\exp\left(-\frac{1}{4\sqrt{\varepsilon}}\right),$$

although the expected reward rose strictly at every step up to $t_{\mathrm{c}}$. This is [[coverage collapse]]: the [[response coverage of a policy|response coverage]] is $6$ at the start and of order $\exp(1/(4\sqrt{\varepsilon}))$ at this step. The step $\tau$ from which the policy stays within $\varepsilon$ comes late:

$$\tau \ge \frac{1}{630\,\eta\sqrt{\varepsilon}}\exp\left(\frac{1}{4\sqrt{\varepsilon}}\right), \qquad \text{and without a penalty } (\beta = 0)\ \text{also} \qquad \tau \ge \frac{2}{315\,\eta}\exp\left(\frac{1}{16\,\varepsilon}\right).$$

```quote
For every $T\geq 1$, if $J^{\star}-J(\pi_{t})\leq\varepsilon$ for every $t\geq T$, then there exists an iteration $\rho$ with $0<\rho<T$ such that [...] For this same $\rho$, the expected reward increases strictly throughout the coverage-collapse phase, [...] These conclusions also hold for $\eta=\infty$. In this case, the lower bound on the number of gradient steps strengthens to
```

```figure
id: best-response-probability-at-coverage-collapse
title: Probability of the best response during the collapse against the accuracy *ε* that training reaches
about: Theorem C.1 of Huang, Jiang, Kakade, Malladi, Krishnamurthy and Foster (2026), arXiv:2611.14467, for a constructed problem with one prompt, a best response, a decoy that earns 3ε less, and about 1/ε worthless responses. Before exact policy gradient settles within ε of the highest reward, the probability of the best response passes between the two curves, exp(−1/(4√ε))/3 and 7 exp(−1/(4√ε)). The grey line is its probability 1/6 at the start. The curves are the bounds of the theorem for ε from 1/2500 to 1/64, not a simulation; the upper one lies below 1/6 for ε below about 0.0045.
x: accuracy *ε* | 0.0004 .. 0.015625 | log
y: probability of the best response | 0.000001 .. 1 | log
series: at the start | 1/6 | grey
series: upper bound in the collapse | 7*exp(-1/(4*sqrt(x)))
series: lower bound in the collapse | exp(-1/(4*sqrt(x)))/3
```

> [!notation]
> - $\tau$ — the step from which on the policy stays within $\varepsilon$ of the highest expected reward.
> - $t_{\mathrm{c}}$ — the step of the collapse, at which the best response is exponentially rare.

## Proof

The source proves it in Appendix C.2. The gradient step on a logit is the learning rate times the probability of that response times its advantage over the average. The worthless responses share half of the probability among $\lceil 1/\varepsilon\rceil$ of them, so each of their logits hardly moves. The two good responses climb, each at a rate proportional to its own probability. The decoy starts with twice the probability and climbs faster, so that at the end of the collapse it holds almost all of the probability, with most of what the best response had at the start. The proof follows the ratios of the three groups: until the worthless responses have become exponentially rare relative to the decoy, the best response stays below about four times their total.

A policy within $\varepsilon$ of the highest reward has to give the best response at least as often as the decoy. After the collapse the ratio of the two must therefore climb from an exponentially small value to $1$. In one step the ratio grows by a factor whose logarithm is at most of the order of $\eta\varepsilon$ times the ratio itself, up to a logarithm of the ratio. While the ratio is tiny it therefore hardly grows at all, which gives the number of steps. For the case with a penalty, a lemma shows that a policy that stays within $\varepsilon$ requires $\beta \le 3\varepsilon/\log 4$, so the penalty is too weak to stop the collapse.

## Remarks

- **What is covered.** The bounds on $\tau$ are lower bounds. With a penalty of $\beta \le 3\varepsilon/\log 4$ or none, the proof gives them already for the first step at which the policy is within $\varepsilon$. The theorem is proved for this one constructed example, chosen for each $\varepsilon$. It does not say that policy gradient collapses on a typical problem. The source expects the same with sampled gradients and larger models, and does not prove it (Section 2.1).
- **The loss can go further.** The theorem names one step at which the probability lies between the two bounds. It does not say that this is the lowest point of the run, and after this step it makes no claim about the reward. Without a penalty the proof follows the collapse further, to a probability below $7\exp(-1/(16\varepsilon))$, which is where the second bound on $\tau$ comes from.
- **What the collapse costs.** The decoy earns only $3\varepsilon$ less than the best response. A policy that has settled on the decoy is good by its reward, and the exponential number of steps is the price of the last $3\varepsilon$. What is lost for that time is the best response itself.
- **It is not lost for good.** The best response keeps a positive probability, and a policy that ends within $\varepsilon$ has recovered it. With exact gradients nothing has to be sampled for that.
- **What the penalty does.** A penalty with $\beta > 3\varepsilon/\log 4$ keeps the policy from staying within $\varepsilon$ at all, and the theorem then says nothing. With every penalty that is weak enough for the policy to settle within $\varepsilon$, the collapse happens first.
- **Small constants matter.** At the step $t_{\mathrm{c}}$, the upper bound on the probability is below the starting value $1/6$ only for $\varepsilon$ below about $0.0045$. At $\varepsilon = 0.001$ the two bounds are about $0.0001$ and $0.003$.
- [[Fixed-reference binary-reward reweighting preserves correct support and pass at k]] is no contradiction. It is about the policy that maximizes a penalized objective, which never gives the correct responses less than the reference does. This theorem is about the path of gradient ascent towards such a policy.
- The source calls the algorithm REINFORCE, writes the learning rate as `α`, the penalty weight as `1/η`, the step $\tau$ as `T` and $t_{\mathrm{c}}$ as `ρ`.
