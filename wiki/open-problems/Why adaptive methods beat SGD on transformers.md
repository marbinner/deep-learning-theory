---
type: open-problem
summary: The evidence that Adam trains transformer language models faster than SGD, and the accounts of it in terms of gradient noise, sign descent, directional sharpness and batch size.
home: "[[Open problems]]"
prerequisites: ["[[Stochastic gradient descent (definition)]]", "[[Adam]]"]
status: open
review: draft
---

> [!open]
> Adam trains transformer language models faster than stochastic gradient descent at the batch sizes in common use: the gap persists when the minibatch noise is removed, shrinks when the batch size is reduced, and is narrowed by updates that use only the sign of the gradient, and each of the papers below offers a different account of it.

**Adaptive methods** are the optimizers that scale the step in each coordinate by a running estimate of the size of the gradient there, of which [[Adam]] is the one the papers below study, and [[Stochastic gradient descent (definition)|stochastic gradient descent]] is the update that uses one step size for every coordinate. On transformer language models the first reaches a lower loss than the second at the same number of tokens, by a margin that is large enough that SGD is sometimes left out of comparisons ([[kunstner2023noise]], Section 1); the papers below measure the gap, and each proposes a property of the problem or of the update that would account for it. This page states the question, the evidence that any answer has to fit, and how far each of the accounts that have been tried reaches.

## The question

The question is why, on the same transformer, the same data and the same number of tokens, an adaptive method reaches a lower training loss than SGD at the batch sizes used in practice. It is a question about optimization and not about generalization: the papers below measure training loss, and the one that also reports held-out loss states that the optimizers which reach a lower training loss also reach a lower test loss faster, before over-fitting ([[kunstner2023noise]], Section 5.1).

No paper this page cites states the question as a formal conjecture. Each states a mechanism and a measurement, and the measurements are what an answer has to fit, so the page states them as results and not as a conjecture. A precise statement would have to name four things that the literature at present leaves open: the class of objectives, which must contain the loss of a transformer on text and not only a quadratic; the budget in which the two methods are compared, since at a fixed number of steps a large-batch SGD keeps improving while at a fixed number of tokens it does not ([[sreckovic2025batch]], Section 2.3); the batch size, since the ranking depends on it; and the quantity whose value would predict the ranking before a run is made. The last is what the accounts below propose, each with a different quantity.

## The smallest model that shows it

A diagonal quadratic shows the mechanism that the accounts in terms of coordinate-wise scaling have in mind, and [[pan2023toward]] opens with it. Let the objective be $f(\theta) = 100\theta_1^2 + \sum_{i>1} \theta_i^2$. Its gradient is then 200 times the first coordinate and 2 times every other, and the Hessian has spectral norm 200, so [[Gradient descent (definition)|gradient descent]] with a step size above $1/100$ diverges along the first coordinate, and with a smaller one it moves slowly along the others. An update that scales each coordinate by its gradient, as sign descent does, or by a running estimate of it, as the second-moment division of Adam does, can take a much larger step and reach the minimum in a few steps ([[pan2023toward]], Section 1). The quadratic says what coordinate-wise scaling buys when the curvature is uneven across coordinates, and the question is what plays the part of the first coordinate in a transformer.

## What is known

The first measurement is that the gap does not shrink when the minibatch noise is removed. On PTB, training a small transformer in full batch, where no minibatch noise remains, does not reduce the gap between SGD and Adam, and Adam without momentum still beats SGD with momentum there.

![[The gap between SGD and Adam on a transformer does not shrink in full batch]]

The same paper finds that the gap grows with the batch size over the intermediate sizes, and that SGD's loss does not improve with the batch size as much as Adam's does ([[kunstner2023noise]], Section 3, Figures 3 and 4). A later sweep over more than a thousand training runs of transformer language models reports the other side of the same dependence: the gap is large at the batch sizes in common use and shrinks when the batch size falls.

![[Reducing the batch size shrinks the gap between SGD and Adam on a transformer language model]]

[[kunstner2023noise]] states that its full-batch finding casts doubt on an account in which Adam wins because it estimates the gradient more robustly under heavy-tailed noise, and [[sreckovic2025batch]] states that heavy-tailed noise is unlikely to be the sole reason for Adam's superiority, since a gap remains in full batch (Section 1.1).

The accounts that have been proposed replace noise with a property of the update, of the landscape, or of the training regime. The first account is that, in the large-batch setting, Adam behaves like sign descent with momentum, which moves each coordinate by a fixed amount and so is insensitive to the size of the gradient in that coordinate. In full batch, sign descent with momentum closes most of the gap between SGD and Adam and outperforms normalized gradient descent, which plateaus earlier.

![[Sign descent closes most of the gap between SGD and Adam in full batch]]

The second account is the curvature of the loss along the direction the update takes, the [[Directional sharpness|directional sharpness]], and the paper that introduces it measures it to be much larger for the SGD update than for the updates of adaptive methods on transformer training.

![[The SGD update on a transformer has a much higher directional sharpness than adaptive updates]]

The account in terms of noise has a theorem behind it, which says what clipping buys when the noise may have no finite variance. It is a statement about an arbitrary smooth objective, and it is the theoretical support that the source offers for clipping.

![[Clipped stochastic gradient descent converges under heavy-tailed noise]]

The theorem does not say that the noise of a transformer meets its condition, and the experiment that tests the practical claim finds that global clipping alone does not close the gap.

![[Global gradient clipping does not close the gap between SGD and Adam on a transformer language model]]

The measurement of the noise itself is on the page [[Heavy-tailed gradient noise]], which collects what [[zhang2020adaptive]] reports for BERT on text and for ResNet50 on ImageNet and the later measurements that disagree with it at large batch sizes. This page does not restate that measurement; it rests on the observations above, which are about the gap and not about the distribution of the noise.

## What a solution would have to show

An account that answers the question would have to do five things, each of which one of the results above adds to the demand.

1. **It would have to hold without minibatch noise.** A statement in terms of the distribution of the gradient estimate has to explain a gap that is present, and no smaller, in full batch ([[The gap between SGD and Adam on a transformer does not shrink in full batch]]).
2. **It would have to move with the batch size in the observed direction.** The gap shrinks at small batch sizes, where the noise is larger ([[Reducing the batch size shrinks the gap between SGD and Adam on a transformer language model]]); [[sreckovic2025batch]] states that heavy-tailed noise is unlikely to be the sole reason for Adam's superiority, since a gap remains in full batch (Section 1.1), and that heavy-tailed class imbalance, directional sharpness and Hessian heterogeneity do not explain why increasing stochasticity shrinks the gap (abstract).
3. **It would have to name the property of the update that matters.** Sign descent closes most of the gap in full batch ([[Sign descent closes most of the gap between SGD and Adam in full batch]]), and the directional sharpness of the update separates SGD from adaptive methods ([[The SGD update on a transformer has a much higher directional sharpness than adaptive updates]]).
4. **It would have to come with a rate for both algorithms in a class that contains a transformer.** The theorem on clipping is a rate for one algorithm under a condition on the noise and an arbitrary smooth objective ([[Clipped stochastic gradient descent converges under heavy-tailed noise]]); no result this page cites gives a rate for Adam that is better than that of SGD on a class of transformer losses.
5. **It would have to say whether the cause is the architecture, the data or their interaction.** [[zhang2020adaptive]] measures an attention model and a ResNet on both Wikipedia and synthetic Gaussian input, and concludes that both the architecture and the data distribution shape the noise (Section 5.3); [[pan2023toward]] compares its transformers with a ResNet but does not vary the data (Appendix E). Both find the property not uniform across architectures; only the first separates the architecture from the data.

## Approaches tried

**Heavy-tailed gradient noise and clipping.** [[zhang2020adaptive]] measures the gradient noise of BERT on text as heavy-tailed and proposes that heavy-tailed noise is one cause of the poor performance of SGD and that clipping the gradient, or the update in each coordinate, addresses it. It proves that clipped gradient descent reaches a rate for noise with a bounded moment of order at most two that its lower bound matches, and it designs a coordinate-wise clipping rule that surpasses Adam on BERT pretraining and fine-tuning. The approach stops at two places. The theorem is about an arbitrary smooth objective and the noise condition is assumed, not derived from the transformer. And the experiment on PTB finds that global clipping, the form the theorem is about, speeds SGD up without closing the gap, so the paper itself moves to coordinate-wise clipping.

**Sign descent and normalized updates.** [[kunstner2023noise]] varies the batch size up to the full batch and finds the gap unaffected or larger, which the paper reads as evidence against the noise of the gradient estimate being the cause, and then compares the two methods with simpler updates. Sign descent with momentum closes most of the gap in full batch and outperforms normalized gradient descent, which plateaus earlier, and the paper states that sign descent can be worse than SGD at small batch sizes, so the account has to explain a behavior that changes with the batch size. It stops at the absence of a theory: the paper states that there is limited theory explaining the benefits of sign descent in deep learning, and that why sign descent works in the deterministic setting has not been explored.

**Directional sharpness and coordinate-wise clipping.** [[pan2023toward]] replaces the noise of the gradient by the curvature along the update direction. It measures the directional sharpness of several optimizers under the same local geometry, finds it much larger for SGD than for adaptive methods, attributes the difference to a small fraction of coordinates with large gradient and large curvature, and proposes coordinate-wise clipping, which lowers the sharpness and speeds up training. The account stops at a local statement: the measured quantity is the curvature at points of a run, the theorem is about one step in the worst case, and the positive correlation between the coordinates of the gradient and of the Hessian is stated as a conjecture. The paper does not give a convergence rate for Adam.

**The batch size and the mean update of signed methods.** [[sreckovic2025batch]] treats the batch size as the variable to be explained and runs over a thousand training runs across sizes and token budgets. It reports that well-tuned SGD at a small batch size is competitive with Adam, that SignSGD with momentum tracks Adam across batch sizes, and that the other accounts — heavy-tailed class imbalance, directional sharpness and Hessian heterogeneity — describe aspects of the failure of large-batch SGD without explaining its dependence on the batch size. It proposes a mechanism: the mean update of unclipped SGD does not depend on the batch size at fixed parameters and learning rate, while that of signed methods does, through the signal-to-noise ratio, and it supports this with a stochastic differential equation approximation and finite-time bounds. It stops at the same place as the others for a theory of Adam: its bounds are for signed methods without momentum and rest on symmetry assumptions on the noise, its experiments are at academic scale, and it states that its measurements of directional sharpness do not by themselves explain why the diagnosis changes with the batch size.

The accounts are not exclusive. [[kunstner2023noise]] states that sign descent and Adam are similar in large batch and that Adam still wins at small batch, and [[pan2023toward]] offers directional sharpness as a different explanation of the effectiveness of coordinate-wise clipping, in contrast to the heavy-tailed-noise account, and does not say how the two accounts are to be combined. No result this page cites gives the rate that item 4 of the previous section asks for.