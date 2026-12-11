---
type: concept
summary: "Adding and subtracting weight differences to combine or remove abilities, and why this works."
home: "[[Scale and emergence]]"
prerequisites: ["[[Fine-tuning (definition)]]", "[[Gradient descent (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The difference between the fine-tuned weights of a task and the pretrained weights — the task vector — can be negated to erase the task, added to the vectors of other tasks to build a multi-task model, and, under full-batch gradient descent, is exactly a scaled negative gradient after one epoch of fine-tuning, which is why adding it approximates multitask training.

**Task arithmetic and model merging** is the family of methods that edit or combine pretrained models by arithmetic on their weights. A model is fine-tuned on each task, the difference between its fine-tuned weights and the pretrained weights is kept as a [[Task vector]], and the vectors are then added, negated or combined element-wise to produce a new model — no new training, no data from the tasks, no architecture change. [[ilharco2023editing|Ilharco et al. 2023]] introduced the procedure and showed it forgets, combines and does analogies across image and text tasks; [[wortsman2022model|Wortsman et al. 2022]] showed that averaging the weights of fine-tuned models alone improves accuracy; [[yadav2024ties|Yadav et al. 2023]] measured where plain addition loses accuracy and fixed it; and [[zhou2025vectors|Zhou et al. 2025]] gave the first rigorous theory of why short-interval task vectors merge well, proving that a one-epoch task vector is a scaled negative gradient and that task arithmetic matches multitask training up to a second-order curvature term.

## Intuition

Fine-tuning moves the weights away from the pretrained point; [[yadav2024ties|Yadav et al. 2023]] measure that many parameters change over the course of fine-tuning but only have a small impact on performance, and that the task's performance depends on a small fraction of high-magnitude values. The task vector $\tau = \theta_{\mathrm{ft}} - \theta_{\mathrm{pre}}$ keeps that move, redundant values and all. If the moves of different tasks point in nearly independent directions — [[Task vectors from different tasks are typically close to orthogonal|they do, empirically]] — then adding the moves does not undo them; the source speculates that this is why addition interferes little with the pretrained knowledge outside the moved directions. Negation runs the move backwards, and the model loses accuracy on the task the vector came from while control tasks barely change (Section 3 of the source). The scaling $s$ of [[Task arithmetic (definition)|task arithmetic]] trades the strength of the edit against the damage to the rest of the model, and is chosen on held-out data.

The same picture explains why the procedure sometimes fails. When tasks share parameters — both want the same weight to move, in opposite directions — the sum cancels the two moves and simple averaging might compromise the performance on both tasks; [[yadav2024ties|Yadav et al. 2023]] call this interference and show it grows with the number of merged models. And when the scaling grows past the neighborhood of the pretrained weights where the disentanglement error is small, the tasks interact and the arithmetic fails — the account of [[ortiz2023task|Ortiz-Jimenez et al. 2023]], who trace the working regime to weight disentanglement near the pretrained weights.

## The smallest model that shows it

One linear regression shows the whole theory. Let the tasks be linear models $\overline{L}_t(\theta) = \lVert y_t - X_t \theta \rVert^2$ on the same inputs, each fine-tuned from $\theta_{\mathrm{pre}}$ by full-batch [[Gradient descent (definition)|gradient descent]] with learning rate $\eta$ for one epoch, one step per task. A single step on task $t$ moves the weights by $-\eta \nabla \overline{L}_t(\theta_{\mathrm{pre}}) = 2\eta X_t^\top (y_t - X_t \theta_{\mathrm{pre}})$, so the task vector is exactly this, and the multitask vector is

$$\tau_{\mathrm{MT}} = -2\eta \sum_t X_t^\top (y_t - X_t \theta_{\mathrm{pre}}) = -\eta \nabla \sum_t \overline{L}_t(\theta_{\mathrm{pre}}),$$

the negative gradient of the summed loss at the pretrained point, scaled by $\eta$ — the statement of [[A one-epoch task vector equals a scaled negative gradient]] in the one place it can be checked by hand. Adding the task vectors with scaling $s$ therefore lands on the point that one step of gradient descent on the summed loss with learning rate $s\eta$ lands on: task arithmetic *is* one epoch of multitask training, with the learning rate rescaled. From the second epoch on the two procedures part: the curvature term $C$ of [[Task arithmetic approximates multitask training up to a second-order term]] is not zero even here, because the Hessian of the squared loss carries the term $X_t^\top X_t$ from the Jacobian of the model, and a two-task example with $y_1 = y_2$ already separates them — after two epochs task arithmetic sits at the one-epoch point while joint training has moved on. The interesting content of the theory is that, under full-batch gradient descent and for feed-forward networks with bounded weights and activations, the gap is bounded by a second-order term in $\eta$.

## Formal statement

The theory is three statements. The first is exact and model-free: under [[Full-batch gradient descent on empirical task losses|full-batch gradient descent]], the multitask vector after one epoch is the scaled negative gradient of the summed task losses.

![[A one-epoch task vector equals a scaled negative gradient]]

The second extends it to every epoch: task arithmetic with scaling $s$ equals multitask training after one epoch and differs from it after $k > 1$ epochs only by a curvature term of order $\eta^2$.

![[Task arithmetic approximates multitask training up to a second-order term]]

The third bounds that curvature term for a class of architectures: on a feed-forward network with bounded weights and inputs and activations with bounded derivatives, the term is controlled by the number of tasks, the number of epochs and the weight norms, and vanishes for [[Rectified linear activation|ReLU]] activations because their Hessian is zero.

![[A bound on the curvature term holds for feed-forward networks with bounded weights and activations]]

Together they say what task arithmetic is: an approximation to multitask training whose error is of order $\eta^2$ when the step size is small. The exactness at one epoch is the reason the procedure works at all, and the bound says when the approximation should hold.

The empirical side is the mirror image: what the arithmetic does to a model, measured.

![[Negating a task vector erases its task with little effect elsewhere]]

![[Adding task vectors builds multi-task models]]

![[Task vectors from different tasks are typically close to orthogonal]]

![[Interference limits naive task arithmetic and TIES-Merging removes it]]

![[Averaging fine-tuned models of one task beats the best single model]]

![[Merging models fine-tuned for one epoch matches merging converged models]]

## Evidence and limits

The evidence is five papers and their benchmarks. [[ilharco2023editing|Ilharco et al. 2023]] show negation dropping the accuracy on eight CLIP image classification tasks by 45.8 points on ViT-L/14 with little change on ImageNet, and toxicity in GPT-2, addition reaching 98.9% of two specialized models for pairs and 91.2% for all eight CLIP tasks, and analogies transferring across sentiment domains and photo subpopulations. [[wortsman2022model|Wortsman et al. 2022]] show the greedy soup beating the best model of a hyperparameter sweep by 0.7 points on ImageNet and reaching 90.94% top-1 with a greedy soup of 14 of 58 ViT-G models. [[yadav2024ties|Yadav et al. 2023]] show TIES-Merging beating task arithmetic by 2.5 points on eleven (IA)3 tasks with a validation set, with the margin growing with the number of merged tasks, and an oracle sign vector reaching 72.0 against 73.1 for the multitask model. [[zhou2025vectors|Zhou et al. 2025]] prove the three statements above and measure the first-epoch dominance of the gradient norm across seven vision benchmarks.

The limits are as clear as the evidence. The theory is for full-batch gradient descent; the source of the theorems says its analysis does not apply exactly to stochastic or adaptive optimizers, and the closed-form bound covers feed-forward networks only, not convolutional networks or transformers. The empirical results are on CLIP, T5, ViT and (IA)3 models on the listed benchmarks; no source reports a text experiment for the one-epoch merge, and the orthogonality observation is an observation with a speculation attached, not a proved cause. The claim that interference explains the merged model's drop rests on measurements of parameter values, not on a proof. [[ortiz2023task|Ortiz-Jimenez et al. 2023]] report that task arithmetic works best near the pretrained weights and that fine-tuning in the tangent space amplifies the effect, an account [[zhou2025vectors|Zhou et al. 2025]] connect to their own, in which models that stay closer to the pretrained base are more mergeable; and they show the procedure fails on randomly initialized models, so the working regime is acquired in pretraining. What none of the five shows is a bound that separates the working regime from the failing one.

## Relation to other ideas

Task arithmetic is the weight-space face of an older idea: it is [[Model soup (definition)|model merging]] of task vectors rather than of whole models, and the two coincide when the vectors are summed with uniform weights.

The wiki uses "task vector" for two unrelated objects; see [[Well-conditioned source task vectors]] and [[Isotropic target task distribution]] for the sense in the [[Fine-tuning theory]] literature, the vector of task coefficients in the representation of a source task.

What is open, in the source's own words: whether the second-order bound of [[zhou2025vectors|Zhou et al. 2025]] can be extended to transformers and to stochastic gradient descent, and what in pretraining makes the working regime exist at all. Whether interference can be predicted from the task vectors before merging, which would turn [[yadav2024ties|Yadav et al. 2023]]'s correction into a selection rule, is an open problem of this wiki, not of any of the five papers.