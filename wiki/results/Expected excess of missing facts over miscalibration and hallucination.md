---
type: result
summary: For any posterior over the fact distribution and any model, the expected excess of the missing facts rate over miscalibration and hallucination is small.
rigor: proved
kind: theorem
provenance: published
source: "[[kalai2024calibrated]]"
locator: "Theorem 1"
assumes:
  - "[[Observed factoids are facts]]"
independent-of:
  - target
  - architecture
  - initialization
  - objective
  - algorithm
  - regime
about:
  - "[[Hallucination and calibration]]"
models: []
architectures: []
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $\nu$ be any distribution over fact distributions $\rho$ of [[Semantic calibration of a language model]], let $V \subseteq F \subseteq \mathcal{Z}$ be any sets of observed and true [[Hallucination|factoids]], let $q$ be any generated fact distribution, and let $\Pi$ be any partition of the factoids. Write $U = \mathcal{Z} \setminus V$ for the unobserved factoids. Then

$$\mathbb{E}_{\rho \sim \nu}\Bigl[\bigl(\rho(U) - \lVert \rho^{\Pi} - q \rVert_{\mathrm{TV}} - q(G)\bigr)_{+}\Bigr] \le \max_{z \in U} \mathbb{P}_{\rho \sim \nu}\bigl[z \in F\bigr] + |V| \max_{z \in U} \mathbb{E}_{\rho \sim \nu}\bigl[\rho(z)\bigr] ,$$

where $(a)_{+} = \max(0, a)$.

The inequality is the engine of the page: the expected excess of the missing facts rate over the miscalibration and the hallucination rate is at most the probability that an unobserved factoid is a fact, plus the number of observed factoids times the largest expected probability of an unobserved one.

```quote
For any $\nu\in\Delta(\Delta(Y))$, any $O\subseteq F\subseteq Y$, any $g\in\Delta(Y)$, and any partition $\Pi\in{\mathcal{P}}(Y)$, $$\E_{p\sim\nu}\left[\left(p(U)-\bigl\|p^{\Pi}-g\bigr\|_{\mathrm{TV}}-g(H)\right)_{+}\right]\leq\max_{y\in U}\Pr_{p\sim\nu}[y\in F]+|O|\max_{y\in U}\E_{\nu}[p(y)],$$ where $H:=Y\setminus F$ and $U:=Y\setminus O$.
```

> [!notation]
> - $\nu$ — a distribution over fact distributions: the posterior over the world given the training data.
> - $V$ — the observed factoids: the factoids that the training data contain, with the empty factoid.
> - $U$ — the unobserved factoids: the factoids that the training data do not contain.
> - $a$ — a real number; $(a)_{+}$ is $\max(0,a)$.
> - $\mathrm{TV}$ — the total variation distance between two distributions, a number in $[0,1]$.

## Proof

In the source, Section 6 proves the inequality from Lemma 2, which bounds the expected gap between a distribution and a coarsening of it on a set, and from the observation that the expected probability the model gives to the unobserved facts is at most the largest probability that an unobserved factoid is a fact.

## Remarks

- The theorem assumes nothing about how $q$ was produced and about which partition is used, and the only condition on the world is that the observed factoids are facts, $V \subseteq F$: the data are restricted only by that, and the target, the architecture, the initialization, the objective, the algorithm and the regime are unrestricted.
- The corollaries of the page apply Markov's inequality to the non-negative quantity in the expectation and the Good-Turing bound of the source's Appendix A to replace the missing facts rate by the monofact estimate. The two terms on the right are what the regularity assumptions of [[Regular factoid world]] make small: the first is the expected fraction of the unobserved factoids that are facts, $\mathbb{E}[|F \cap U|]/|U|$, and the second is bounded by $|F|/|U|$, the ratio of facts to unobserved factoids.
- The source notes that the inequality holds for any partition $\Pi$, which is why it covers the adaptive bins of [[Miscalibration of a generative model]] and the fixed-width bins of its Appendix B.3.
