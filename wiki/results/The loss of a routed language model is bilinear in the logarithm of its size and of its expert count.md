---
type: result
summary: "For decoder-only Transformer language models with routed feed-forward layers, the validation loss is bilinear in the logarithm of the dense size and of the number of experts, so adding experts helps less at a larger scale."
rigor: empirical
provenance: published
source: "[[clark2022unified]]"
locator: "Section 4, Eq. (1) and Table 3"
assumes: ["[[Mixture of experts layer]]", "[[A multi-trillion-token English text corpus]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[A fixed training duration across model sizes]]", "[[AdamW]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Diminishing returns from adding experts]]"]
about: ["[[Neural scaling laws]]", "[[Scaling laws for mixture of experts]]"]
unreported: [initialization]
review: draft
---

For decoder-only Transformer language models whose feed-forward layers are routed $E$ ways, trained on [[A multi-trillion-token English text corpus|a corpus of English text]] for [[A fixed training duration across model sizes|a fixed number of tokens]], the validation loss $R$, the cross-entropy per token on held-out text, is fitted by

$$\log_{10} R = a_1 \log_{10} p_{\mathrm{act}} + a_2 \log_{10}\hat E + a_3 \log_{10} p_{\mathrm{act}} \log_{10}\hat E + a_4,$$

where $p_{\mathrm{act}}$ is the number of active parameters, that is the dense model size, and $\hat E$ is the number of experts passed through a saturating transform,

$$\frac{1}{\hat E} = \frac{1}{E - 1 + \left(\frac{1}{E_{\mathrm{start}}} - \frac{1}{E_{\max}}\right)^{-1}} + \frac{1}{E_{\max}},$$

which equals $E_{\mathrm{start}}$ at $E = 1$ and tends to $E_{\max}$ as $E$ grows. With $a_1 < 0$ and $a_2 < 0$ the loss falls as a power law in the dense size and in the number of experts. With $a_3 > 0$ the log-log slope of the loss in the number of experts, $a_2 + a_3 \log_{10} p_{\mathrm{act}}$, is negative and rises towards zero as the dense size grows, so adding experts always lowers the loss at these sizes but lowers it less at a larger scale: the [[Diminishing returns from adding experts|return on adding experts]] falls with scale.

For Sinkhorn-BASE routing the fit is $a_1 = -0.082$, $a_2 = -0.108$, $a_3 = 0.009$, $a_4 = 1.104$, $E_{\mathrm{start}} = 1.847$ and $E_{\max} = 314.478$; for routing trained by reinforcement learning and for hash routing the exponents and the constant differ in the second or third decimal place and the same form fits with a held-out error of the same size, but the two parameters of the saturating transform do not: $E_{\max}$ is 314 for Sinkhorn-BASE, 470 for routing trained by reinforcement learning and 478 for hash routing, and $E_{\mathrm{start}}$ is 1.847 for Sinkhorn-BASE, 1.880 for routing trained by reinforcement learning and 4.175 for hash routing. The law is fitted to 168 models — the three routing techniques over six dense sizes and nine expert counts from 2 to 512, with the dense baselines — and its held-out root-mean-square error in the logarithm of the loss is between $0.0056$ and $0.0058$, against $0.008$ to $0.009$ for a law that separates the two variables.

> [!notation]
> - $\hat E$ — the saturating transform of the number of experts that the law is written in.
> - $E_{\mathrm{start}}$ — the value of $\hat E$ at one expert: the number of experts at which the power law in $E$ begins.
> - $E_{\max}$ — the ceiling that $\hat E$ approaches as the number of experts grows.
> - $a_1$, $a_2$, $a_3$, $a_4$ — the coefficients of the bilinear law: the exponents on the dense size and on the saturated number of experts, the interaction of the two, and the constant. The source writes them `a`, `b`, `c` and `d`.

```quote
Our main hypothesis is that the converged log-loss of a Routing Network is bilinear in the terms $\log N$ and $\log\widehat{E}$, where $\hat{E}$ is a saturating transformation of $E$. Specifically, we fit the 6-parameter scaling law:

$\displaystyle\!\!\!\log L(N,E)\triangleq a\log N{+}b\log\widehat{E}{+}c\log N\log\widehat{E}{+}d$

(1)

$\displaystyle\text{where}\quad\frac{1}{\widehat{E}}\triangleq\frac{1}{E-1+\left(\frac{1}{E_{\text{start}}}-\frac{1}{E_{\max}}\right)^{-1}}+\frac{1}{E_{\max}}.$
```

## Method

The models are decoder-only Transformers with relative positional encodings, a SentencePiece vocabulary of 32,000 tokens and a feed-forward width four times the model width; every other feed-forward layer is replaced by a routed layer with the same number of experts, and the router sends each token to its single highest-scoring expert (Section 2.1 and Appendix A). The dense model sizes run from 15 million to 1.3 billion parameters, with 6 to 24 layers, and the expert counts are 2, 4, 8, 16, 32, 64, 128, 256 and 512. Every model is trained for 250,000 steps of 2048 tokens in batches of 256, which is 130 billion tokens, with AdamW, a learning rate warmed up to $2\times10^{-4}$ over the first 1,500 steps and then decayed by a cosine schedule to $2\times10^{-5}$. The loss is the cross-entropy per token on a held-out set drawn from the same distribution, and the reported value is the best evaluation over training.

## Remarks

- The source's logarithms are base 10, which is why the law is written with $\log_{10}$; the exponents do not depend on the base, but the constant $a_4$ does.
- The saturating transform matters for the extrapolation: without it the effective parameter count of the next result is unbounded, and the source says that the values of $E_{\max}$ differ between routing techniques, from 314 for Sinkhorn-BASE to 478 for hash routing.
- The source reports that the separable law of the form $a_1\log p_{\mathrm{act}} + a_2\log E + a_4$ fails: it overestimates the performance of large models with many experts, because the exponent on $E$ rises with the dense size.
- The source does not report the distribution of the initialization, only that different seeds change the initialization and the expert parallelism, and that runs with different seeds differ by at most $0.01$ in the loss before 100,000 steps (Appendix A).
- The paper also fits the law in the inference cost and the ratio of total to active parameters, which brings models with a different number of experts per token and a different frequency of routed layers under one fit; that form is not restated here.
