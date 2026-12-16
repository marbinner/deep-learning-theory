---
type: result
summary: On Waterbirds, CelebA and MultiNLI with ResNet-50 and BERT, group DRO with default regularization has poor worst-group test accuracy, while a stronger l2 penalty or early stopping raises worst-group accuracy by 10 to 40 points over ERM.
rigor: empirical
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Abstract; Sections 3.1 and 3.2; Table 1 and Figure 2"
assumes: ["[[Group-shift classification benchmarks]]", "[[Models start from pretrained weights]]", "[[Stochastic gradient descent with momentum]]", "[[AdamW]]"]
uses: ["[[Group DRO (definition)]]", "[[L2 regularization (definition)]]", "[[Early stopping of an iterative algorithm]]"]
unreported: [objective]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
about: ["[[Distributionally robust optimization]]"]
review: draft
---

On the three group-shift benchmarks, group DRO with the default regularization and training schedule does not improve worst-group test accuracy over empirical risk minimization. Both methods fit the training data almost perfectly, including the worst group, and both have high average test accuracy, so the worst-group training loss is near zero while the worst-group test accuracy is low. Strong regularization changes the outcome: with a larger $\ell_2$ penalty on ResNet-50, or with early stopping on all three models, group DRO attains substantially higher worst-group test accuracy than ERM while keeping average test accuracy high.

The reported worst-group test accuracies are:

- With a strong $\ell_2$ penalty, group DRO against ERM reaches $84.6\%$ against $21.3\%$ on Waterbirds and $86.7\%$ against $37.8\%$ on CelebA. On MultiNLI, increasing the $\ell_2$ penalty on BERT gave similar or worse robust accuracy than the default BERT model with no $\ell_2$ penalty.
- With early stopping, group DRO against ERM reaches $86.0\%$ against $6.7\%$ on Waterbirds, $88.3\%$ against $25.0\%$ on CelebA and $77.7\%$ against $66.0\%$ on MultiNLI.
- Without strong regularization, ERM has worst-group test accuracies of $60.0\%$, $41.1\%$ and $65.7\%$ on Waterbirds, CelebA and MultiNLI, and group DRO performs similarly, with near-perfect training accuracy on every group.

```quote
However, we find that naively applying group DRO to overparameterized neural networks fails:
these models can perfectly fit the training data,
and any model with vanishing average training loss
also already has vanishing worst-case training loss.
Instead, the poor worst-case performance arises from poor generalization on some groups.
By coupling group DRO models with increased regularization—a stronger-than-typical $\ell_{2}$ penalty or early stopping—we achieve substantially higher worst-group accuracies,
with 10–40 percentage point improvements
on a natural language inference task and two image tasks, while maintaining high average accuracies.
Our results suggest that regularization is important for worst-group generalization in the overparameterized regime, even if it is not needed for average generalization.
```

## Method

The benchmarks are [[Waterbirds]], [[CelebA]] and [[MultiNLI]]. ResNet-50 is fine-tuned on Waterbirds and CelebA and `bert-base-uncased` on MultiNLI, both from pretrained weights (Appendix C.2). Waterbirds has $4795$ training examples, CelebA $162770$ and MultiNLI $206175$; their smallest groups have $56$, $1387$ and $1521$ training examples (Section 2.1).

The ResNet-50 runs use SGD with momentum $0.9$ and batch size $128$, with batch normalization, no dropout and no data augmentation, and a fixed learning rate that depends on the penalty strength. The default $\ell_2$ penalty is $\lambda = 0.0001$; the standard runs train for $300$ epochs on Waterbirds and $50$ epochs on CelebA, with learning rates $0.001$ and $0.0001$ respectively. The strong-$\ell_2$ runs use $\lambda=1.0$ on Waterbirds and $\lambda=0.1$ on CelebA with learning rate $0.00001$; the early-stopping ResNet-50 runs train for one epoch with the default penalty (Appendix C.2).

The BERT runs use `bert-base-uncased`, AdamW with a linearly decaying learning rate starting at $0.00002$, dropout and no $\ell_2$ penalty, with batch size $32$. Standard runs train for $20$ epochs and early-stopping runs for $3$ epochs; the paper also tried $\ell_2$ penalties from $0.01$ to $10.0$ without improving robust accuracy (Appendix C.2). The two reported measures are average test accuracy and worst-group test accuracy, with training accuracy and worst-group training accuracy measured on the same groups.

## Remarks

- The finding is an observation on these three datasets, two architectures, group definitions and hyperparameter grids. It is not a theorem that strong regularization helps every group DRO problem, and the paper's convex analysis in Section 4 and optimization guarantee in Section 5 do not explain the overparameterized empirical result.
- The default models are not trained under [[No explicit regularization]]: ResNet-50 uses batch normalization and an $\ell_2$ penalty of $0.0001$, and BERT uses dropout. The paper's point is that these defaults still permit near-perfect training fit, not that there is no regularization at all.
- The group label is available for every training example in the definition of [[Group DRO (definition)]]. In the experiments the groups come from prior knowledge of the spurious attribute, and the test distribution breaks its correlation with the label (Section 2.1).
- The paper also studies group adjustments that modify the group weights by a constant (Section 3.3) and finds further improvements with strong regularization in Waterbirds and CelebA. Those results use a different objective from the empirical group DRO estimator and are not part of this statement.
- The source does not name the classification loss function in the main text or Appendix C.2; it reports accuracy and describes the default and strong regularization. The explicit regularization is recorded in the statement and its Method, while the unnamed loss function is listed under `unreported` for the objective part.
