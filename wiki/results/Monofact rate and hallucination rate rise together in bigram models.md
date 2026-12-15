---
type: result
summary: In bigram models trained on Pareto-sampled movie six-tuples, the hallucination rate rises as the monofact rate grows, from about 0% to about 50% as the monofact share goes from 0% to 100%.
rigor: empirical
provenance: published
source: "[[miao2026hallucination]]"
locator: "Section 3.1, Figure 2"
assumes:
  - "[[Independent documents from a fixed language distribution]]"
  - "[[One factoid per document]]"
  - "[[Training data contains only facts]]"
  - "[[Unconditional generation]]"
  - "[[Structured facts with Pareto frequencies]]"
about:
  - "[[Calibrating rare factual predictions]]"
unreported:
  - target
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

Train bigram models on training sets of movie six-tuples whose fact frequencies are sampled from a Pareto multiset of shape $\gamma$, so that the [[Monofact estimate|monofact estimate]] of the training data ranges from about $0\%$ to about $100\%$ while the sampling stays i.i.d. and only facts are seen. The [[Hallucination rate|hallucination rate]] of the trained bigrams rises as the monofact rate grows, roughly linearly, the source reporting the rate climbing from about $0\%$ to about $50\%$ as the monofact share grows from $0\%$ to $100\%$ and the trend roughly matching a factor-$0.5$ slope. The miscalibration of the models and the empirical bin-wise KL divergence of [[Empirical lower bound on hallucination from bin-wise KL divergence]] move together with the monofact rate as well.

```quote
The left panel of Fig. 2 shows an approximately linear rise in hallucination as the monofact rate grows: the hallucination rate climbs from $\approx 0\%$ to $\approx 50\%$ when the monofact share increases from $0\%$ to $100\%$. This trend roughly matches the factor-$0.5$ slope.
```

> [!notation]
> - $\gamma$ — the shape parameter of the Pareto distribution of the fact frequencies; it sets the monofact rate of the training data.

## Method

The source draws $10{,}000$ movie six-tuples (actor, co-star, movie, director, genre, year) from the IMDb non-commercial dataset, replicates each fact a number of times drawn from a Pareto distribution of shape $\gamma$ with fixed scale $1$ to set the monofact rate, and samples $|S| = 10{,}000$ statements with replacement to train each bigram model, which then generates an equal number of new six-tuples; a generated statement is a hallucination when it is not one of the true six-tuples. Each dot of the source's Figure 2 is a sample of statements. The source reports trigram experiments that gave qualitatively identical findings, which it does not report as results because they risk being considered overpowered for its six-entity statements.

## Remarks

- This is a measurement on the source's synthetic data, not a statement about trained language models; the source motivates the Pareto sampling with the power-law patterns reported in natural language.
- The source reads the positive relation as an empirical confirmation of the bound of [[Hallucination lower bound for calibrated language models]]; the bound is a lower bound for any algorithm under its conditions, and this measurement says nothing about whether those conditions hold of the data.
- The source reports the hallucination rate and the miscalibration measured on the same generation, and its hallucination rate is over the whole generated set; it reports no rate for the unseen facts alone.
- The source reports that the relationship among monofact rate, miscalibration and hallucination is invariant across the $n$-gram orders tried, and that higher-order models memorize better and hallucinate less.