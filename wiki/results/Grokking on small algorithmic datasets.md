---
type: result
summary: On small algorithmic tables, a transformer can fit the training data almost perfectly while validation accuracy stays at chance, then reach almost perfect validation accuracy much later.
rigor: empirical
provenance: published
source: "[[power2022grokking]]"
locator: "Section 3.1 and Figure 1, with Appendix A.1"
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Train a small transformer on a small table of binary-operation equations, presenting each operand and each result as a separate token with no numerical meaning. The network can first fit the training equations almost perfectly while its accuracy on the held-out equations stays at the chance level of the task. It then sometimes rises to almost perfect held-out accuracy much later, after two to three orders of magnitude more optimization steps. In the reported example the operation is division modulo 97, with half of the table used for training: training accuracy is close to perfect before 1000 optimization steps, and validation accuracy shows little improvement until about 100,000 steps and approaches the level of training accuracy near 1,000,000 steps.

The delay is not specific to that operation. It appears for a range of binary operations, optimizers and dataset sizes, and is most pronounced when the training set is close to the smallest size on which the network generalizes at all. As the fraction of the data used for training falls, the number of steps needed to reach high validation accuracy grows quickly, while the number needed for high training accuracy does not.

## Method

The experiments use a decoder-only transformer with two layers, width 128 and four attention heads, about $4 \cdot 10^{5}$ non-embedding parameters. The datasets are tables of equations of the form `a ∘ b = c` for a binary operation on the integers modulo 97 or on the symmetric group on five elements; each element is a token and the model is trained to predict the result token. A random fraction of the equations is held out for validation, and loss and accuracy are measured only on the answer.

Most runs use AdamW with learning rate $10^{-3}$, weight decay $1$, batch size 512 or half the training set if that is smaller, and $10^{5}$ updates. The example of the first paragraph and the other results of Section 3.1 use Adam without weight decay and a budget of $10^{6}$ updates, so that the late rise in validation accuracy is not cut off. Each dataset size was run with three random seeds, except the learning-time curves, which aggregate seven seeds. Weight decay is compared with full-batch gradient descent, dropout, gradient and weight noise, and other learning rates in Section 3.3.

## Remarks

The paper does not identify a mechanism; it reports the training curves and argues that small algorithmic datasets are a controlled setting for studying generalization beyond memorization. Its claim is about these small transformers and tables, not about the training of large language models. The name *grokking* for the delayed rise comes from this paper.
