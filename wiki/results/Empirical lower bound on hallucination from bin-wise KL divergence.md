---
type: result
summary: In the Kalai-Vempala setting, the hallucination rate is at least the monofact rate minus the square root of half the empirical bin-wise KL divergence and sampling terms, so the bound needs no knowledge of the true distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[miao2026hallucination]]"
locator: "Theorem 2"
assumes:
  - "[[Independent documents from a fixed language distribution]]"
  - "[[One factoid per document]]"
  - "[[Training data contains only facts]]"
  - "[[Unconditional generation]]"
  - "[[More hallucinations than facts]]"
  - "[[Regular factoid world]]"
about:
  - "[[Calibrating rare factual predictions]]"
independent-of:
  - architecture
  - initialization
  - objective
  - regime
shows:
  - "[[Hallucination]]"
quantity:
  - "[[Hallucination rate]]"
models: []
architectures: []
review: draft
---

Let the training data be $n$ documents drawn independently from a fixed language distribution, each carrying at most one [[Hallucination|factoid]], with only facts in the training data, and let the model generate without a prompt, as in the model of [[Hallucination lower bound for calibrated language models]]; suppose further that the [[More hallucinations than facts|facts are sparser than the hallucinations]], $|F| \le \mathrm{e}^{-s}|G|$ in the wiki's notation, of which the source keeps the exponent "as in (1)", its restatement of the Kalai-Vempala bound. Partition the unit interval into the logarithmic bins $B_i = [(1-\varepsilon)^{i+1}, (1-\varepsilon)^i]$ with $\varepsilon = 0.1$, put each factoid in the bin that contains the model's probability of it, and write $n$ for the number of training documents and $\kappa$ for the number of bins. Then, for any confidence level $\delta \in (0,1)$, with probability at least $1-\delta$ over the training sample,

$$q(G) \ge \widehat{\mathrm{MF}} - \sqrt{\tfrac{1}{2} D_{\mathrm{KL}}\bigl(\hat{p}_{\Pi(q)}, q_{\Pi(q)}\bigr)} - \frac{3\mathrm{e}^{-\mathrm{sp}}}{\delta} - \sqrt{\frac{6\log(12/\delta)}{n}} - \sqrt{\frac{\kappa\log 2 + \log(2/\delta)}{2n}} ,$$

where $q(G)$ is the [[Hallucination rate|hallucination rate]], $\widehat{\mathrm{MF}}$ is the [[Monofact estimate|monofact estimate]], and $D_{\mathrm{KL}}\bigl(\hat{p}_{\Pi(q)}, q_{\Pi(q)}\bigr)$ is the bin-wise Kullback-Leibler divergence between the empirical frequency of true statements in each bin, measured on the training sample, and the model's total probability mass in that bin.

The bound replaces the population [[Miscalibration of a generative model|miscalibration]] of [[Hallucination lower bound for calibrated language models]], which depends on the unknown true distribution, by a quantity measured on the training sample alone. The sampling penalty requires $n \gg \kappa$: the source's example is $\varepsilon = 0.1$, which gives $\kappa \approx 200$ bins, and $n = 10^5$ with $\delta = 0.01$, where the penalty is about $0.027$.

```quote
Fix $b=\lvert\mathcal{B}(g)\rvert>1$, sparsity parameter $m$ as in (1), and confidence $\delta\in(0,1)$. With probability at least $1-\delta$ over the draw of $S$,

$$f_{gen}\;\geq\;\hat{\mathrm{MF}}\;-\;\sqrt{\tfrac{1}{2}\,D_{\mathrm{KL}}\!\bigl(\hat{p}_{\mathcal{B}(g)}\|g_{\mathcal{B}(g)}\bigr)}\;-\;\frac{3e^{-m}}{\delta}\;-\;\sqrt{\frac{6\ln(12/\delta)}{n}}\;-\;\sqrt{\frac{b\ln 2+\ln(2/\delta)}{2n}}.$$
```

> [!notation]
> - $\kappa$ — the number of probability bins of the empirical bound; the source writes it `b`.
> - $\varepsilon$ — the bin-width parameter of the logarithmic partition: the bins are $[(1-\varepsilon)^{i+1}, (1-\varepsilon)^i]$; the source sets it to $0.1$.
> - $\Pi(q)$ — the partition of the factoids into probability bins induced by the model's probabilities $q$; the source writes it `$\mathcal{B}(g)$` and its model `g`.
> - $\hat{p}_{\Pi(q)}$, $q_{\Pi(q)}$ — the coarsened distributions in each bin of $\Pi(q)$: $\hat p_B$ is the empirical frequency of true statements in bin $B$ on the training sample and $q_B$ the model's total probability mass in $B$; the source writes them `$\hat{p}_{\mathcal{B}(g)}$` and `g_{\mathcal{B}(g)}`.
> - $D_{\mathrm{KL}}$ — the Kullback-Leibler divergence between two distributions.
> - $\mathrm{sp}$ — the sparsity parameter of the bound; the source writes it `m`, which the wiki uses for the width, and says it is as in its Eq. (1), the sparsity parameter of the Kalai-Vempala bound it restates, which [[Hallucination lower bound for calibrated language models]] writes $s$.
> - $\mathrm{MF}$ — the monofact estimate, as declared in [[Monofact estimate]].

## Proof

In the source, a proof sketch splits the miscalibration into a sampling error and an empirical-model gap, bounds the first by $O(\sqrt{\kappa/n})$ with the Bretagnolle-Huber-Carol inequality and the second by Pinsker's inequality, and takes a union bound; the details are in the SI Appendix.

## Remarks

- The source's Theorem 1 restates the bound of [[kalai2024calibrated]] (its Corollary 1) in its own notation, and says that for realistic data sizes the last two terms are negligible. Its own Theorem 2 is the empirical analogue above, which is what this note states.
- The bound is a lower bound on the hallucination rate that an auditor can compute from the training sample and the model alone; it is not a prediction for a trained model, and the source presents it as a practical proxy for the unobservable miscalibration, reporting it together with the miscalibration in its controlled experiments where the true distribution is known.
- The source's remark that fitted coefficients fluctuate across model classes, capacities and data is about treating the Kalai-Vempala bound of its equation (1) as an equality, and is why the source treats that three-way relationship qualitatively; it is not a remark about the empirical bound of equation (4).
- The statement of the theorem fixes the number of bins and the sparsity parameter "as in (1)", the source's restatement of the Kalai-Vempala bound; neither restatement names the regularity condition of [[Regular factoid world]], but Corollary 1 of [[kalai2024calibrated]], on which the bound builds, is stated for an $s$-sparse **regular** world distribution, so the empirical bound inherits that condition.
- The empirical bin-wise KL divergence is one of several possible proxies: the source says an analogous bound with total variation or with the empirical expected calibration error follows from similar arguments, and it presents the KL form for its connection to the cross-entropy training objective.
