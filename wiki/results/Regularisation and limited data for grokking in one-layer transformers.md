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

- With no weight decay ($\lambda = 0$), no grokking occurs within 40,000 epochs and the excluded loss does not rise, which the authors read as the generalizing circuit never forming.
- With weight decay, the reported time to grok is about 3,000 epochs at $\lambda = 0.3$, 5,000 to 10,000 epochs at $\lambda = 1$, and about 20,000 epochs at $\lambda = 3$.
- With 60% or more of the pairs in the training set, the model generalizes immediately; with 10% or 20% it does not grok within 40,000 epochs.
- For $P = 53$, the model does not generalize with $\lambda = 1$ but does grok with $\lambda = 5$. For $P = 401$ no grokking was found for any $\lambda \in \{0.3, 0.5, 1, 3, 5, 8\}$; the model generalized immediately.
- Dropout on the MLP neurons with rate 0.2 or 0.5 also produces grokking, in all three seeds tried. An $\ell_1$ penalty with strength 1, 10 or 100 does not.

## Method

The architecture and optimizer are those of [[Fourier multiplication algorithm for modular addition]], with the weight decay or the other regularizer varied as stated and a budget of 40,000 epochs. The data fraction is the share of the $113^2$ ordered pairs used for training; the rest are test pairs. Each setting is run with three random seeds.

## Remarks

The result is about this architecture and task. The paper says that weight decay or some other form of regularization is needed here, but it does not claim that grokking never occurs without explicit regularization in other settings; [[Grokking as delayed feature learning from a lazy start]] reports grokking with no weight decay. The reported times for the weight-decay sweep are the paper's numbers and are not monotone in $\lambda$ as its surrounding sentence describes, so this note records the numbers without drawing a direction from them.
