---
type: result
summary: Duplicating a small share of the training examples while fine-tuning on synthetic biographies raises miscalibration and lowers the hallucination rate of free-form generation, without harming prompted recall.
rigor: empirical
provenance: published
source: "[[miao2026hallucination]]"
locator: "Sections 3.2, 5.1 and 5.2, Figures 4, 6 and 7, Table 1"
assumes:
  - "[[Independent documents from a fixed language distribution]]"
  - "[[Unconditional generation]]"
  - "[[Structured facts with Pareto frequencies]]"
unreported:
  - target
  - initialization
  - objective
  - regime
about:
  - "[[Calibrating rare factual predictions]]"
independent-of: []
shows:
  - "[[Hallucination]]"
quantity:
  - "[[Hallucination rate]]"
uses:
  - "[[Miscalibration of a generative model]]"
models: []
architectures:
  - "[[Transformers]]"
review: draft
---

Fine-tune a language model on synthetic biographies whose fact frequencies are controlled by a Pareto shape parameter, and duplicate a small share of the training examples ($5\%$ to $30\%$ of them, by a factor of $5\times$ to $10\times$) during part of the training. The duplication raises the [[Miscalibration of a generative model|miscalibration]] of the model and the bin-wise Kullback-Leibler divergence of [[Empirical lower bound on hallucination from bin-wise KL divergence]] and lowers the [[Hallucination rate|hallucination rate]] of its free-form generation: in the encoder-decoder models the drop is up to about $40\%$ when the injection comes in the last stage of training, and in the decoder-only models $8\%$ to $10\%$ when it comes in the first stage, while the prompted factual recall stays at about its pre-injection level. The source compares the three regimes while holding the monofact rate of the training data constant, and says this isolates the causal effect of the intentional miscalibration on the model's outputs.

```quote
Fig. 6 tracks SFT metrics when miscalibration is injected at step 510 on a dataset with a 27.65% monofact rate. Miscalibration and empirical KL divergence rise and remain elevated, yet the hallucination rate drops by roughly 40%. [...] This pattern reverses for decoder-only models (Table. 1). Both GPT2-Medium and GPT2-Large benefit more from first-stage upweighting for hallucination mitigation, leading to reduction of 8 - 10%.
```

> [!notation]
> - $\gamma$ — the shape parameter of the Pareto distribution that the fact frequencies are sampled from; it sets the monofact rate of the training data, from $15.5\%$ to $99.8\%$ over the values the source sweeps.

## Method

The source fine-tunes T5-Small, T5-Large, GPT2-Medium and GPT2-Large on $10{,}000$ synthetic biographies, each with seven attributes (name, birth date, hometown, college, major, job title, employer) sampled from pools of different sizes, the biography text assembled from four randomly selected template variants; the training sets are sampled from Pareto distributions of varying shape $\gamma$ with a fixed vocabulary and training budget. It tracks four metrics every five steps: the hallucination rate of free-form generation, the miscalibration (the total variation distance between the true and the model's distribution), the empirical KL divergence, and the inaccuracy of prompted recall, whether the most likely completion of a prompt matches the ground truth. The three regimes are a baseline without reweighting, last-stage upweighting (duplication during the final training stage) and first-stage upweighting (duplication early, then standard training). Two significance results are reported apart: the hallucination reduction holds in six of eight configurations at $p < 0.01$, and a Kolmogorov-Smirnov test on the bin-wise miscalibration and KL divergence distributions finds all eight upweighting configurations significant at a $0.01$ threshold besides those with duplication factor $1$.

## Remarks

- The source reports the hallucination reduction in six of eight configurations at $p < 0.01$, with the effectiveness varying systematically with the monofact rate and being most pronounced at high monofact rates; combining first- and last-stage upweighting does not help.
- What the source's results suggest is a confidence redistribution: upweighting makes the model overconfident on the upweighted instances, concentrating probability mass in high-confidence bins, which reduces the probability of sampling from the uncertain tail where monofacts and plausible falsehoods are statistically indistinguishable. It says targeted duplication of monofacts specifically is future work.
- The hallucination rate and the prompted inaccuracy are not complements in the source's measurement: a model can have low inaccuracy on prompted recall and a high hallucination rate in free-form generation, or the reverse.
- The source lists as limitations that upweighting may bias the model towards the upweighted facts, that the experiments are on the [[Structured facts with Pareto frequencies]] of its Section 4, and that duplication may harm systematic generalization, such as arithmetic or letter counting.
- The companion measurement on bigram models is [[Monofact rate and hallucination rate rise together in bigram models]]; the article [[Calibrating rare factual predictions]] shows both.