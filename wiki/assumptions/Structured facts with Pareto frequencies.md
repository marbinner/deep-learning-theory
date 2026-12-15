---
type: assumption
summary: The facts are structured biographical attributes of a person, each generated biography drawn from a Pareto multiset of them.
axis: data
source: "[[miao2026hallucination]]"
locator: "Sections 1 and 4"
review: draft
---

The domain is a set of **structured facts**: statements in a fixed domain whose truth is decided by annotation rather than by a rule that can be checked from the training data. In the source's experiments they take two forms. The $n$-gram experiments use comma-separated movie six-tuples (actor, co-star, movie, director, genre, year) drawn from the IMDb non-commercial dataset: the true facts are replicated a number of times drawn from a Pareto multiset, and $10{,}000$ instances are sampled with replacement to train each model. The fine-tuning experiments use biographies of a person made of seven attributes — name, birth date, hometown, college, major, job title and employer. Each attribute is drawn from a pool of values, and the pools have different sizes — $100{,}000$ unique names against $174$ unique college majors in the source's data — so that the facts have a long-tailed frequency; the biography text is assembled from four randomly selected template variants. In both datasets the training set is a multiset of such facts whose frequencies follow a Pareto distribution of shape $\gamma$: sweeping $\gamma$ with a fixed scale gives a continuum from dense duplication of the facts to samples in which almost every fact appears once, which is what tunes the [[Monofact estimate|monofact estimate]] while keeping the sampling i.i.d.

```quote
To closely mirror the “Factoid Assumptions” of Kalai and Vempala (Kalai and Vempala, 2024, §4.1), our $n$-gram dataset consists of comma-separated six-tuples and each document only consists of one fact. [...] We derive the true-fact set $T$ from the IMDb non-commercial dataset (IMDb, 2024). Each entry is a six-tuple Actor, Co-star, Movie, Director, Genre, Year. [...] We generated 10,000 unique biographies, each containing seven attributes: name, birth date, hometown, college, major, job title, and employer. Each attribute was sampled from pools of varying sizes to create natural frequency imbalances—for instance, 100,000 unique names versus 174 unique college majors—mirroring the long-tailed distributions observed in real-world knowledge bases. [...] A heavy-tailed Pareto distribution [...] with shape $\gamma$ and scale $x_{m}$, proves ideal. Sweeping $\gamma$ with a fixed $x_{m}$ = 1 yields a smooth continuum from dense duplication to monofact-dominated samples (Fig. 1).
```

> [!notation]
> - $\gamma$ — the shape parameter of the Pareto distribution of the fact frequencies of the source's experiments; larger $\gamma$ gives a higher monofact rate, the source's SFT training sets spanning $15.5\%$ to $99.8\%$ over the values it sweeps.

## Remarks

- The source motivates the Pareto sampling with the power-law patterns reported in natural language, and says that among the distribution families tested it was the most effective for controlling the monofact rate.
- This is a condition on the data of the source's experiments, not on the data of the bound of [[Hallucination lower bound for calibrated language models]], which holds for any language distribution; the source treats the bound "as a guide" and varies the monofact rate and the miscalibration directly rather than checking its conditions.
- The source says the experiments focus on these structured facts and that generalization to other domains and fact types remains to be established.