---
type: result
summary: In one-layer transformers on modular addition, grokking does not occur without a regularizer or with too little data, and the amount of weight decay and of data changes when it happens.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Section 5.3, Appendix C.2.2 and Appendix D.1"
about: ["[[Grokking]]"]
review: draft
---

For one-layer transformers on modular addition with $P = 113$ and 30% of the input pairs, the mainline setting of [[Fourier multiplication algorithm for modular addition]], the paper reports the following.

- In a typical run with no weight decay ($\lambda = 0$), no grokking occurs and the excluded loss does not rise, which the authors read as the circuit for the generalizing algorithm not forming at all.
- With weight decay, the paper says that less of it makes grokking slower and more of it makes grokking faster, in Section 5.3, in Appendix D.1 and in the caption of its Figure 27. The times that Appendix D.1 gives in the same sentence run the other way: about 3,000 epochs at $\lambda = 0.3$, 5,000 to 10,000 epochs at $\lambda = 1$, and about 20,000 epochs at $\lambda = 3$. The direction and the times do not agree, and the paper does not say why. This wiki relies on the direction, which the paper states three times, and not on the times.
- With 60% or more of the pairs in the training set, the model generalizes immediately; with 10% or 20% it does not grok within 40,000 epochs.
- For $P = 53$, the model does not generalize with $\lambda = 1$ but does grok with $\lambda = 5$. For $P = 401$ no grokking was found for any $\lambda \in \{0.3, 0.5, 1, 3, 5, 8\}$ at 30% of the pairs; the model generalized immediately. With $\lambda = 1$, models trained on 5% or 10% of the pairs overfit and never generalized.
- Dropout on the MLP neurons with rate 0.2 or 0.5 also produces grokking, in all three seeds tried. An $\ell_1$ penalty with strength 1, 10 or 100 does not.

```quote
As the figure shows, no grokking occurs, and excluded loss does not increase, suggesting that the model does not form the circuit for generalizing algorithm at all. [...] Smaller amounts of weight decay lead to slower grokking, while larger amounts of weight decay lead to faster grokking—on average, it takes around 3k epochs for models to grok with weight decay $\lambda=0.3$, 5-10k epochs for the models to grok with weight decay $\lambda=1.0$, and 20k epochs for the models to grok with weight decay $\lambda=3.0$. [...] While grokking did not occur with $\ell_{1}$ regularization, we found that it does occur for all three seeds using dropout with $p=0.2$ or $p=0.5$.
```

## Method

The architecture and optimizer are those of [[Fourier multiplication algorithm for modular addition]], with the weight decay or the other regularizer varied as stated and a budget of 40,000 epochs. The data fraction is the share of the $113^2$ ordered pairs used for training; the rest are test pairs. The dropout and $\ell_1$ settings are each run with three random seeds, as the paper states for those settings; the paper reports five seeds for the mainline model and four other runs for the same architecture, five seeds for the two-layer models, and three models each for the $P = 401$ data-fraction runs, and gives no count for the weight-decay sweep or the other data fractions.

## Remarks

- **The direction of the effect of weight decay.** The paper states three times that more weight decay makes grokking faster, and gives three numbers that say the opposite. The numbers at $\lambda = 0.3$ and $\lambda = 3$ are most likely exchanged, but the paper does not say so. Cite this note for the direction and not for the times.
- The result is about this architecture and task. The paper says that weight decay or some other form of regularization is needed here, but it does not claim that grokking never occurs without explicit regularization in other settings; [[Grokking as delayed feature learning from a lazy start]] reports grokking with no weight decay.
- The stated direction, that less weight decay makes grokking slower, is what [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] expects. It is not listed as support, because the printed times run the other way. That a network with modulus 53 groks with weight decay 5 and does not generalize with weight decay 1 bears on [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]], in which the number of examples needed does not depend on the weight decay.
