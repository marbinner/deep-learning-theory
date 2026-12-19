---
type: result
summary: In realizable pool-based active learning, a learner that splits the version space nearly as evenly as possible and outputs the majority vote once it is pure enough labels the pool within a log factor of the best learner.
rigor: proved
provenance: published
source: "[[gonen2013efficient]]"
locator: "Theorem 5"
assumes: ["[[Approximately greedy with an approximate majority vote]]", "[[Realizable labels from the hypothesis class]]"]
independent-of: [architecture, initialization, objective, regime]
shows: []
excludes: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let $X=\{x_1,\ldots,x_M\}$ be a pool of inputs, $\mathcal{F}$ a hypothesis class and $P$ a distribution over the class, and let the labels of the pool be given by a target that is a hypothesis of the class (the realizable case: the teacher is one of the class's own hypotheses). Let the label oracle be written `L` in the source, $T$ the label budget, and let the best possible learner on the pool need $\mathrm{OPT}_{\max}$ labels in the worst case over targets. An algorithm is **$\alpha$-approximately greedy** with respect to $P$ if at every step the pool point it queries splits the current version space as evenly as the best pool point allows, up to the factor $\alpha$, and it outputs an approximate majority vote when the version space is pure enough. Then for every target and every

$$T\geq\alpha\bigl(2\log(1/P(h))+\log(\beta/(1-\beta))\bigr)\cdot\mathrm{OPT}_{\max},$$

the algorithm outputs the correct labels of the whole pool. Here $h$ is the target and $P(h)$ its probability under $P$. The factor $\log(1/P(h))$ depends on the target only through its probability under $P$: the bound scales as $O(\log(1/P(h))\cdot\mathrm{OPT}_{\max})$, which the source notes is stronger than the guarantee of Golovin and Krause (2010), which replaces $P(h)$ by the smallest probability $p_{\min}$ of any hypothesis of the class and so degrades when the class contains hypotheses of very small probability; the factor depends on the target only through its probability under $P$ and is not known a priori unless additional assumptions are made (lines 432-438 of the source).

```quote
#### Theorem 5 .

Let $X=\{x_{1},\ldots,x_{m}\}$. Let $\mathcal{H}$ be a hypothesis class, and let $P$ be a
distribution over $\mathcal{H}$. Suppose that $\mathcal{A}$ is $\alpha$-approximately greedy with respect to $P$.
Further suppose that it outputs a $\beta$-approximate majority vote. If $\mathcal{A}$ is executed with input $(X,L,T)$ where $L\Lleftarrow h\in\mathcal{H}$, then for all

$$T\geq\alpha(2\ln(1/P(h))+\ln(\frac{\beta}{1-\beta}))\cdot\mathrm{OPT}_{\max},$$

$\mathcal{A}$ outputs $L(1),\ldots,L(m)$.
```

> [!notation]
> - $P(h)$ — the probability the distribution $P$ gives the target $h$: its mass under the fixed distribution over the hypothesis class.
> - $h$ — the target: the hypothesis of the class whose labels the pool carries. The source writes it `h`.
> - $\alpha$ — the approximation factor of the greedy rule: the queried point splits the version space within this factor of the best split.
> - $\beta$ — the purity threshold of the approximate majority vote: the algorithm outputs the majority vote once the version space gives it probability at least $\beta$.
> - $\mathrm{OPT}_{\max}$ — the worst-case label complexity of the best active learner on the pool: the fewest labels with which some learner labels the pool correctly for every target.
> - $T$ — the label budget: the number of labels the algorithm is allowed to request.
> - $M$ — the size of the pool: the number of inputs to be labelled. The source writes it `m`, which the wiki reserves for the width.
> - $\gamma$ — the margin: the maximal margin of the labeling of the pool by the target, as the source defines it in Lemma 8; the wiki's [[Margin (definition)]] writes the margin of one example with the symbol $u$.

## Remarks

- The source writes the class as `\mathcal{H}`, the target as `h`, the distribution over the class as `P`, the pool size as `m` and the oracle as `L`, and uses `\ln`; the wiki keeps the distribution, the target and the logarithm, writes the pool size $M$ and names the class `\mathcal{H}` in the quote only.
- The theorem is the target-dependent refinement of the bound of Golovin and Krause (2010), which replaces $P(h)$ by the smallest probability $p_{\min}$ of any hypothesis of the class and so degrades when the class contains hypotheses of very small probability; the source proves the improvement holds only for algorithms that output an approximate majority vote (Theorem 6 of the source shows an approximately greedy algorithm that does not can need $\frac{m}{\lceil\log m\rceil}\cdot\mathrm{OPT}_{\max}$ labels on thresholds on the line).
- The guarantee is about the number of labels requested on a given pool, in the realizable case: every label the oracle gives is consistent with the target, and the algorithm must output the target's labels on the whole pool. The fixed distribution $P$ is part of the statement — it fixes what "approximately greedy" means and what $P(h)$ is — but it is not an assumption on the labelling: the source says that in the worst-case analysis the fixed distribution "is only an analysis tool, and does not represent any assumption on the true probability of the possible labelings".
- Applied to homogeneous halfspaces with the distribution uniform on the unit ball, the source's Algorithm ALuMA is $4$-approximately greedy and outputs a $2/3$-approximate majority vote with high probability (Lemma 7 of the source), giving the label complexity $O(\log(1/P(h))\cdot\mathrm{OPT}_{\max})$, and with the margin lower bound that the probability of the target is at least $(\gamma(h)/2)^{d}$, half its largest margin to the power of the dimension, where $\gamma(h)$ is the maximal margin of the labeling of the pool by $h$ (Lemma 8 of the source), a bound in terms of the margin of the target.