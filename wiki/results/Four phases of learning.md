---
type: result
summary: Sweeping the learning rate and weight decay of the decoder separates training into comprehension, grokking, memorisation and confusion, with grokking in a band between comprehension and memorisation.
rigor: empirical
provenance: published
source: "[[liu2022towards]]"
locator: "Section 4 and Appendix A"
about: ["[[Grokking]]"]
review: draft
---

Over a grid of decoder learning rates and decoder weight decays, with the embedding learning rate fixed, training falls into four regions, defined by whether training and validation accuracy exceed 90% within $10^5$ steps and whether validation accuracy reaches 90% within $10^3$ steps of training accuracy.

- **Comprehension.** Both accuracies exceed 90%, and validation reaches 90% within $10^3$ steps of training.
- **Grokking.** Both accuracies exceed 90%, but validation lags training by more than $10^3$ steps.
- **Memorisation.** Training accuracy exceeds 90% and validation accuracy does not within the budget.
- **Confusion.** Neither accuracy exceeds 90% within the budget.

The same four regions appear for addition regression, addition classification and permutation regression in the toy model, and for a transformer on modular addition. Grokking lies between comprehension and memorisation. A faster or more capable decoder moves a run towards memorisation, and a faster but simpler one moves it towards confusion.

## Method

The toy model sums the learned embeddings of the two input symbols and passes the sum through a decoder. The embeddings are one-dimensional, for non-modular addition on ten symbols (45 training pairs) and for the permutation group on three elements (24 training pairs), with the operation hard-coded in the decoder. The embeddings are trained with Adam at learning rates in $[10^{-5}, 10^{-2}]$ and zero weight decay; the decoder with AdamW at learning rates in $[10^{-5}, 10^{-2}]$ and weight decays in $[0, 10]$ for regression or $[0, 20]$ for classification. The transformer uses 256-dimensional embeddings for a prime modulus of 53, a decoder-only transformer, and a sweep over decoder learning rate and weight decay.

## Remarks

The phase boundaries depend on the threshold of 90% and on the budget of $10^5$ steps. The paper also induces grokking on MNIST, with a depth-three width-200 MLP, one thousand training examples and enlarged initialization, and finds the same four regions with a 60% validation threshold. It presents grokking as a phase caused by hyperparameters rather than as a necessary stage of learning.
