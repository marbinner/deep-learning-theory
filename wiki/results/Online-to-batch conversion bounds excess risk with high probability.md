---
type: result
summary: "With i.i.d. examples, a convex hypothesis class and losses in [0,1], the averaged online hypothesis has excess risk at most average regret plus sqrt(8 log(2/δ)/T), with probability at least 1 minus δ."
rigor: proved
kind: theorem
provenance: published
source: "[[hazan2019introduction]]"
locator: "Theorem 9.5"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Convex hypothesis class]]", "[[Convex loss in the parameters]]", "[[Loss values in the unit interval]]"]
independent-of: [target, initialization, algorithm, regime]
uses: ["[[Online convex optimization]]", "[[Regret of an online optimizer]]", "[[Population risk]]", "[[Excess risk]]", "[[Hypothesis class]]"]
shows: []
quantity: ["[[Population risk]]", "[[Excess risk]]"]
about: ["[[Online learning and regret]]"]
review: draft
---

Let $\mathcal{C}$ be the hypothesis class, a convex subset of Euclidean parameter space ([[Convex hypothesis class]]), let $T$ examples $(x_1, y_1), \dots, (x_T, y_T)$ be drawn independently from a data distribution $\mathcal{D}$ ([[Training set drawn independently from the data distribution]]), and let the loss $\ell$ be convex in the parameters ([[Convex loss in the parameters]]) and take values in $[0, 1]$ ([[Loss values in the unit interval]]). Run any online algorithm $\mathcal{A}$ on the losses $\ell_t(\theta) = \ell(f(x_t; \theta), y_t)$, producing hypotheses $\theta_1, \dots, \theta_T$ in the class, and let $\bar{\theta} = \frac{1}{T}\sum_{t=1,\dots,T} \theta_t$ be their average. Then, for every $\delta > 0$, with probability at least $1 - \delta$ over the draw of the $T$ examples,

$$R(\bar{\theta}) \le R(\theta^\star) + \frac{\mathcal{R}_T(\mathcal{A})}{T} + \sqrt{\frac{8 \log(2/\delta)}{T}} ,$$

where $R(\theta) = \mathbb{E}_{(x,y) \sim \mathcal{D}}[\ell(f(x;\theta), y)]$ is the [[Population risk|population risk]], $\theta^\star$ is a minimizer of $R$ over the hypothesis class, and $\mathcal{R}_T(\mathcal{A})$ is the [[Regret of an online optimizer|regret]] of $\mathcal{A}$ after $T$ steps. The left side minus $R(\theta^\star)$ is the [[Excess risk|excess risk]] of the averaged hypothesis.

```quote
#### Theorem 9.5 .

Let ${\mathcal{A}}$ be an OCO algorithm whose regret after $T$ iterations is guaranteed to be bounded by $\mathrm{{Regret}}_{T}({\mathcal{A}})$.
Then for any $\delta>0$, with probability at least $1-\delta$, it holds that

$$\mathop{\mbox{\rm error}}(\bar{h})\leq\mathop{\mbox{\rm error}}(h^{\star})+\frac{\mathrm{{Regret}}_{T}({\mathcal{A}})}{T}+\sqrt{\frac{8\log(\frac{2}{\delta})}{T}}.$$
```

> [!notation]
> - $\mathcal{C}$ — the feasible set of the online problem.
> - $\mathcal{A}$ — the online algorithm whose regret is converted into a risk bound.
> - $\bar{\theta}$ — the average $\frac{1}{T}\sum_{t=1,\dots,T} \theta_t$ returned by the reduction.
> - $\theta^\star$ — a minimizer of the population risk over the hypothesis class.
> - $\mathcal{R}_T(\mathcal{A})$ — the regret of an online optimizer after $T$ steps.
> - $\delta$ — the failure probability of the high-probability bound.

## Proof

The source proves the theorem in Section 9.2.2. Under the assumption that the loss lies in $[0, 1]$, the differences $R(\theta_t) - \ell_t(\theta_t)$ form a bounded martingale difference sequence with increments at most one in absolute value, and Azuma's inequality bounds their average with probability at least $1 - \delta/2$ by $\sqrt{2\log(2/\delta)/T}$. The analogous martingale for $\theta^\star$ gives a second such bound, and combining both with the regret inequality for the average of the hypotheses and convexity of the loss gives the displayed bound. The reduction and the theorem assume that the hypothesis class is convex and the loss is convex (Algorithm 29 and Section 9.2 of the source), and the boundedness of the loss is stated at the start of the proof (Section 9.2.2).

## Remarks

- The statement converts a deterministic worst-case regret bound into a high-probability bound on the excess risk of the averaged hypothesis; the algorithm $\mathcal{A}$ can be any online convex optimization algorithm with a regret bound, not only [[Online gradient descent]].
- The hypothesis class must be convex so that the average $\bar{\theta}$ of the hypotheses played online is itself in the class. The source notes that a similar reduction can be carried out for discrete hypothesis classes (Section 9.2), but the theorem quoted here is for the convex case.
- The loss bound in $[0, 1]$ is used for the martingale concentration; without it the square-root term would be replaced by a bound depending on the range of the loss.
- The source writes the hypotheses as `h_t`, the returned average as `\bar{h}` and the population risk as `error(h)`; this note writes the parameter vectors $\theta_t$, $\bar{\theta}$ and the [[Population risk|population risk]] $R$.
