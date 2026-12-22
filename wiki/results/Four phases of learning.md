---
type: result
summary: Sweeping the learning rate and weight decay of the decoder separates training into comprehension, grokking, memorisation and confusion, with grokking in a band between comprehension and memorisation.
rigor: empirical
provenance: published
source: "[[liu2022towards]]"
locator: "Section 4 and Appendix A"
supports: ["[[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]"]
about: ["[[Grokking]]"]
review: draft
---

In the toy model, over grids of the learning rate of the decoder and of the weight decay of the decoder, with the learning rate of the embeddings fixed at $10^{-3}$, training falls into four regions, named by whether training and validation accuracy exceed 90% within $10^5$ steps, and by how many steps pass between the step at which training accuracy reaches 90% and the step at which validation accuracy does. Figure 6(b)(c)(d) of the source are such grids; its Figure 6(a) is a grid of the two learning rates, of the representation and of the decoder, and the diagrams of Appendix G fix the learning rate of the representation at $10^{-3}$ and sweep that of the decoder against a third hyperparameter.

- **Comprehension.** Both accuracies exceed 90% within $10^5$ steps, and the step at which validation accuracy reaches 90% is fewer than $10^3$ steps after the step at which training accuracy does.
- **Grokking.** Both accuracies exceed 90% within $10^5$ steps, and validation reaches 90% $10^3$ steps or more later.
- **Memorisation.** Training accuracy exceeds 90% within $10^5$ steps and validation accuracy does not; the gap between the two is not defined.
- **Confusion.** Neither accuracy exceeds 90% within $10^5$ steps; the gap between the two is not defined.

```quote
For each choice of learning rate and weight decay, we compute the number of steps to reach high (90%) training/validation accuracy. The 2D plane is split into four phases: comprehension, grokking, memorization and confusion, defined in Table 1 in Appendix A. Both comprehension and grokking are able to generalize (in the "Goldilocks zone"), although the grokking phase has delayed generalization. Memorization is also called overfitting, and confusion means failure to even memorize training data. [...] Common phenomena emerge from these different tasks: (i) they all include four phases; (ii) The top right corner (a fast and capable decoder) is the memorization phase; (iii) the bottom right corner (a fast and simple decoder) is the confusion phase; (iv) grokking is sandwiched between comprehension and memorization, which seems to imply that it is an undesirable phase that stems from improperly tuned hyperparameters.
```

The same four regions appear for addition regression, addition classification and permutation regression in the toy model, where the learning rate of the embeddings is fixed at $10^{-3}$ and the weight decay of the decoder is swept. Grokking lies between comprehension and memorisation. In the phase diagrams the fast and capable decoder corner (top right) is the memorisation phase and the fast and simple decoder corner (bottom right) is the confusion phase.

## Method

The toy model sums the learned embeddings of the two input symbols and passes the sum through a decoder. The embeddings are one-dimensional, for non-modular addition on ten symbols (45 training pairs) and for the permutation group on three elements (24 training pairs), with the operation hard-coded in the decoder. The embeddings are trained with Adam at learning rates in $[10^{-5}, 10^{-2}]$ and zero weight decay; the decoder with AdamW at learning rates in $[10^{-5}, 10^{-2}]$ and weight decays in $[0, 10]$ for regression or $[0, 20]$ for classification. The transformer uses 256-dimensional embeddings for a prime modulus of 53, a decoder-only transformer, and a sweep over decoder learning rate and weight decay.

## Remarks

The phase boundaries depend on the threshold of 90% and on the budget of $10^5$ steps. The paper also induces grokking on MNIST, with a depth-three width-200 MLP, one thousand training examples and enlarged initialization, and computes a phase diagram over the weight decay of the model and the learning rate of the last layer, which has some similarity to the toy one and names the four phases there; its threshold for validation accuracy is 60%, where the toy diagrams use 90%. It presents grokking as an undesirable phase that stems from improperly tuned hyperparameters and can be remedied with proper tuning.

The support for [[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]] comes from a grid of the two learning rates, that of the embeddings and that of the decoder (Section 4.1, Figure 6(a)). A fast decoder with slowly learned embeddings memorizes. A very slow decoder with fast embeddings generalizes, but late. Training without a delay needs embeddings that learn faster than the decoder, but not by too much. This is shown in the toy model.
