---
type: result
summary: Small transformers on binary operation tables reach near-perfect training accuracy long before their validation accuracy rises above chance, and only much later does the validation accuracy become near perfect.
rigor: empirical
provenance: published
source: "[[power2022grokking]]"
locator: "Sections 3.1 and 3.2, Figures 1 and 2"
about: ["[[Grokking]]", "[[Origin of abrupt capability transitions]]"]
review: draft
---

Let the model be a decoder-only transformer with two layers, width 128 and four attention heads, about $4 \cdot 10^5$ non-embedding parameters, trained on a [[Modular addition task|binary operation task]] whose training set is a random fraction of all equations. For the operations modulo 97 and for the composition of permutations in the group of five elements, the following is observed.

- In the division example, training accuracy reaches near one within $10^3$ optimization steps.
- On division modulo 97 with half of the pairs in the training set, validation accuracy stays close to chance until about $10^5$ steps and reaches near one only after about $10^6$ steps.
- The same delayed rise of validation accuracy occurs for several operations, models, optimizers and training-set fractions. It is most pronounced for fractions close to the smallest at which the operation is learned within the optimization budget.

```quote
Figure 1: Left. Grokking: A dramatic example of generalization far after overfitting on an algorithmic dataset. [...] Training accuracy becomes close to perfect at $<10^{3}$ optimization steps, but it takes close to $10^{6}$ steps for validation accuracy to reach that level, and we see very little evidence of any generalization until $10^{5}$ steps. [...] On the small algorithmic datasets that we study, improved generalization after initial overfitting occurs for a range of models, optimizers, and dataset sizes, and in some cases these effects are extremely pronounced. [...] We found these behaviors to be typical for all the binary operations for dataset sizes that were close to the minimal dataset size for which the network generalized within the allotted optimization budget. For larger dataset sizes, the training and validation curves tend to track each other more closely.
```

> [!notation]
> - $\beta_1$ — the decay rate of the first moment of the gradient in the optimizer.
> - $\beta_2$ — the decay rate of the second moment of the gradient in the optimizer.

## Method

The mainline transformer has two layers, width 128 and four attention heads, with about $4 \cdot 10^5$ non-embedding parameters. Training uses AdamW with learning rate $10^{-3}$, weight decay $1$, $\beta_1 = 0.9$ and $\beta_2 = 0.98$, a linear learning-rate warmup over the first ten updates, a minibatch of 512 or half the training set, whichever is smaller, and a budget of $10^5$ updates. The runs of Section 3.1 that establish the late rise use Adam without weight decay and a budget of $10^6$ updates. Each experiment is repeated with three random seeds.

The operations are addition, subtraction, multiplication, division and composite polynomial expressions modulo 97, and the composition of permutations in the group of five elements. The operands and the result are separate tokens with no shared internal structure, so the network has to learn the operation from the table alone.

## Remarks

- On [[Origin of abrupt capability transitions]]: this is the observation that gives the open problem's second question its setting — a jump during training, on the axis of training steps — in its first instance: in a two-layer transformer on binary operation tables, validation accuracy stays at chance over three orders of magnitude of optimization steps and then rises to near perfect, with the training set size and the optimizer as factors the paper varies, so the jump is real in what a reader measures and not a property of a metric; what the observation does not give is a mechanism or a derivation of the step at which the rise happens.
- The observation is about accuracy. The paper also reports the validation loss rising and then falling, a double descent in training time, but says that accuracy does not behave non-monotonically. It does not identify a mechanism, and it reports that some operations, including a degree-three polynomial modulo 97, were memorized without generalizing at any fraction of the data tried.
