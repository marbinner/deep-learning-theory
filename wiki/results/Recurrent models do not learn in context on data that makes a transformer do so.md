---
type: result
summary: Recurrent models matched to a transformer in depth, parameters and hidden size never achieve in-context learning on data that makes a transformer do so, and are also worse at in-weights learning.
rigor: empirical
provenance: published
source: "[[chan2022data]]"
locator: "Section 3.3 and Figures 7 and 8"
assumes: ["[[Bursty Omniglot image-label sequences]]", "[[Bursty training sequences]]", "[[Many rare classes]]", "[[Fixed label for each class across training]]", "[[Softmax cross-entropy loss on the query label]]", "[[Four-shot two-way in-context evaluation]]", "[[Adam]]"]
excludes: ["[[In-context learning]]"]
unreported: [initialization, regime]
architectures: ["[[Recurrent networks]]", "[[Transformers]]"]
review: draft
---

Train a recurrent sequence model — a vanilla RNN or an LSTM — on the same [[Bursty Omniglot image-label sequences]] that make a [[Transformers|transformer]] learn in context: 1600 classes, degree of burstiness $0.9$, the same image and label encoders, the same [[Softmax cross-entropy loss on the query label]], and the model matched to the transformer for depth, number of parameters and hidden layer size, with a hyperparameter search for every architecture. Then the recurrent model never achieves in-context learning: on the [[Four-shot two-way in-context evaluation]] it never rises above chance, while the transformer does. The transformer also outperforms the recurrent models on in-weights learning, so the difference is not that the recurrent models are more biased towards in-weights learning.

```quote
In these experiments, we see that the recurrent models are never able to achieve in-context learning, despite the parity in training setup (Fig 7). Interestingly, the transformer actually outperforms the recurrent models on in-weights learning as well (see Fig 8 in the Appendix), indicating that we cannot explain these results by proposing that recurrent models are simply more biased towards in-weights learning than transformers.
```

## Method

Empirical. [[chan2022data]] replace the transformer with a vanilla RNN or an LSTM, matched for depth, number of parameters and hidden layer size, and perform a hyperparameter search for all six architecture-depth combinations: 15 runs for each, 90 runs total (Appendix C.1 of the source). The 12-layer transformer has 831,479 parameters and the 12-layer LSTM 627,959; both are trained on 1600 classes with degree of burstiness $0.9$.

## Remarks

- The comparison holds the training data, the encoders and the loss fixed and varies only the architecture, so the negative result is about the architecture, not the data.
- The source emphasizes that the transformer architecture alone was insufficient for in-context learning: the training data had to exhibit at least burstiness and large numbers of classes too (Section 4 of [[chan2022data]]).
- The result is one data set, one sequence format and one training budget; it does not say that recurrent models cannot in-context learn on other data.
- The in-weights learning of the recurrent models is reported in Figure 8 of the source; the transformer's advantage there is similar or slightly higher, not large.
