---
type: result
summary: The monofact sampler is calibrated to within a term of order one over the square root of the number of documents, and hallucinates at a rate at most the monofact estimate.
rigor: proved
kind: lemma
provenance: published
source: "[[kalai2024calibrated]]"
locator: "Lemma 3"
assumes:
  - "[[One factoid per document]]"
  - "[[Training data contains only facts]]"
  - "[[Monofact sampler]]"
independent-of:
  - target
  - architecture
  - initialization
  - objective
  - regime
shows:
  - "[[Hallucination]]"
quantity:
  - "[[Hallucination rate]]"
  - "[[Miscalibration of a generative model]]"
models: []
architectures: []
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the [[Monofact sampler]] generate from the training data of a world in which each document carries at most one [[Hallucination|factoid]] and the training data contain only facts, which is what makes the observed factoids a subset of the facts. The lemma holds for every world distribution, with no condition on it beyond what the sampler's definition needs, and for every number $n \ge 1$ of training documents and every $\delta \in [0,1]$: with probability at least $1-\delta$ over the training data,

$$q(G) \le \widehat{\mathrm{MF}} \qquad \text{and} \qquad \mathrm{Mis}_\infty(q,\rho) \le 3\sqrt{\frac{\log(4/\delta)}{n}} ,$$

where $q(G)$ is the [[Hallucination rate|hallucination rate]] of the sampler, $\widehat{\mathrm{MF}}$ is its [[Monofact estimate|monofact estimate]], and $\mathrm{Mis}_\infty(q,\rho)$ is its [[Miscalibration of a generative model|miscalibration]] with respect to the world's fact distribution $\rho$ of [[Semantic calibration of a language model]] with no limit on the number of bins.

So a calibrated algorithm can be as good as the lower bound of [[Hallucination lower bound for calibrated language models]] allows: a lower bound much below the monofact estimate does not hold for all algorithms.

```quote
For any $\delta,\lambda\in[0,1],D_{\mathrm{world}},n\geq 1$, $$\Pr_{{\bf x}_{\mathrm{train}}\sim{\mathcal{D}}_{\mathrm{train}}}\left[g(H)\leq\widehat{MF}\mathrm{\ and\ }\mathrm{Mis}_{\infty}(g,p)\leq 3\sqrt{\frac{\ln(4/\delta)}{n}}\right]\geq 1-\delta,$$ where $g=f\circ D_{LM}$ for the above algorithm, $g(H)$ is its hallucination rate, and $\mathrm{Mis}_{\infty}(g,p)$ is defined in Eq. 2. In other words, with high probability one can have a well-calibrated LM that hallucinates with probability close to $\widehat{MF}$.
```

## Proof

In the source, Section 7 proves the two inequalities from the construction of the sampler and the Good-Turing bound of Appendix A: the sampler's fact distribution puts the mass $\widehat{\mathrm{MF}}$ on the unobserved factoids, so its hallucination rate is at most $\widehat{\mathrm{MF}}$, and its miscalibration is at most the gap between the missing facts rate and the monofact estimate.

## Remarks

- The lemma bounds the hallucination rate from above, while the bound of [[Hallucination lower bound for calibrated language models]] is from below. Together they say that the monofact estimate is the right order for the hallucination rate of a calibrated algorithm, up to the miscalibration.
- The source states the lemma for every world distribution, and its proof uses no sparsity and no regularity, which is why the result depends on no condition on the target.
- The sampler needs a document for every factoid and is not efficient. That is why the source says it is a construction for the upper bound rather than a practical algorithm.
