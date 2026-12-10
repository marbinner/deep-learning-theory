---
type: concept
summary: "When a representation learned on many tasks provably reduces the samples needed for a new one."
home: "[[Scale and emergence]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
models: ["[[Linear regression]]", "[[Deep linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A representation learned from many tasks reduces what a new task has to learn from the complexity of the whole composite function to the complexity of its own task-specific part, provided the training tasks are diverse enough to cover the representation; without that coverage the training tasks teach only a slice of it.

**Representation learning for transfer** is the statistical theory of the following scheme: train a feature extractor on many tasks, then fit a small predictor for a new task on top of it. The question the theory answers is how many samples the new task needs, and how that number depends on the number of training tasks, the samples per task, and the relation between the tasks. The answers are of the same shape in the settings that have been analysed: the training tasks pay for the representation, and the new task pays only for its task-specific part, so that a new task with few samples reaches the error that learning it alone would need many samples for, when the training tasks are many and diverse ([[tripuraneni2020theory]], [[du2021fewshot]]).

The idea sits inside the theory of pretraining. [[Fine-tuning theory]] asks what adapting a pretrained model does to its features; this page asks why the pretrained features make a new task cheap in the first place, and which property of the collection of training tasks the gain depends on. The answer, in both of the statistical analyses below, is a condition on the tasks themselves rather than on the network: the task-specific functions have to exercise the directions of the shared representation ([[tripuraneni2020theory]], Definition 3; [[du2021fewshot]], Assumption 4.3).

## Intuition

Write the predictor for task $j$ as a composite $f_j \circ g$, where $g$ is the representation, shared by every task, and $f_j$ is the task-specific function. The [[Two-stage transfer learning (definition)|two-stage procedure]] fits all of them together on the training tasks and then keeps $g$ fixed while it fits $f_0$ for the new task ([[tripuraneni2020theory]], Section 2.1; [[du2021fewshot]], Section 3).

![[Two-stage transfer learning (definition)]]

The representation is never observed. A training task shows $g$ only through its own $f_j$, so the data of task $j$ constrain $g$ only in the directions that $f_j$ uses. If a direction of the representation is invisible to every training task, then no amount of their data distinguishes a representation that has it from one that does not, and a new task that needs it gains nothing from them. [[tripuraneni2020theory]] put this as follows: if a particular component of the true representation is not seen by a corresponding training task, that component cannot be distinguished from a corresponding one in a spurious representation, and when a new task needs it, transfer is not possible (Section 3.3).

Diversity is the condition that rules this out. The training tasks are diverse when the worst-case error of a candidate representation on a new task is controlled by its average error on the training tasks, up to a factor $1/\nu$ and an additive slack ([[tripuraneni2020theory]], Definition 3). Then the samples of all the training tasks, $nT$ of them, estimate the representation, and the new task's samples estimate only its own task function, so the new task's sample complexity loses the complexity of the representation and keeps that of its task-specific class ([[tripuraneni2020theory]], Section 1; [[du2021fewshot]], Section 1).

A related question is asked in a model of two tasks. [[lampinen2019analytic]] compute how much one task helps another in a deep linear network and find that the benefit depends on the singular values of the two tasks and on the overlap of their input feature subspaces, and not on their output directions: what transfers is the input features, not the responses to them (Section 4).

## The smallest model that shows it

The smallest model is the one [[du2021fewshot]] analyse: a [[Low-rank linear representation|low-rank linear representation]], $g(x) = A^\top x$ with $A \in \mathbb{R}^{d \times m}$ and $m \ll d$, and linear task functions, so that task $j$ predicts $x \mapsto w_j^\top A^\top x$. Every task is then a linear map of rank at most $m$, and the shared structure is the column space of $A$.

![[Low-rank linear representation]]

The whole collection of training tasks is a single matrix factorization: the labels of task $j$ are $X_j A w_j$ plus noise, and fitting all tasks jointly chooses $A$ and the $T$ vectors $w_j$. When the task vectors together span $\mathbb{R}^m$, with a bounded condition number, the pooled design identifies the column space of $A$ from all $nT$ samples; the condition is exactly that the smallest singular value of the matrix of task vectors is of the order of the largest ([[du2021fewshot]], Assumption 4.3). When the task vectors do not span the space, the directions they miss are not identified, however many samples each task has ([[tripuraneni2020theory]], Section 3.3).

Once $A$ is known, the new task has to estimate only the $m$ entries of its own task vector. That is the content of the rate: the part of the new task's error that comes from its own samples is of order $m/n_0$, against $d/n_0$ for fitting a linear predictor on the raw inputs, while the price of the representation is paid once, by all the training samples together ([[du2021fewshot]], Section 4).

## Formal statement

The general statement of [[tripuraneni2020theory]] is for arbitrary function classes and an arbitrary bounded Lipschitz loss. The training tasks are diverse in the sense above, and the transfer risk of the two-stage procedure is bounded by the complexity of the representation over the pooled sample size, divided by the diversity, plus the complexity of the task-specific class over the new task's samples (Theorem 3).

![[Task diversity makes the sample complexity of a new task depend only on its task-specific class]]

The bound is the answer to the question of how many samples a new task needs, and it is stated for every number of tasks and samples. The two complexity terms are those of two function classes, so the paper can instantiate it in a model by bounding them: [[tripuraneni2020theory]] do so for multitask logistic regression, for regression by a depth-$K$ network with $\tanh$ activations, and for single-index models (Section 4).

In the linear model the same claim is proved with fast rates, and the constants of the two terms become explicit. The new task's term carries the dimension $m$ of the representation rather than the ambient dimension $d$, and the first term falls with all $nT$ source samples rather than with $T$ alone, which is the improvement over the earlier bounds that decayed only in the number of tasks ([[du2021fewshot]], Section 1).

![[Representation learning gives a fast rate on a new task in a low-rank linear model]]

The quantity that both bounds control is the excess risk on the new task over the true composite, as [[tripuraneni2020theory]] and [[du2021fewshot]] define it.

![[Transfer learning risk]]

A third analysis asks a different question: not how many samples the new task needs, but how much a second task helps. [[lampinen2019analytic]] compute the transfer benefit, the fall in the best test risk on one task when another is learned jointly with it, in a deep linear network whose two heads share an input layer (Section 4).

![[Transfer benefit]]

Their answer is that the benefit is fixed by the singular values of the two teachers and by the overlap of their input feature subspaces, and is independent of their output singular vectors ([[lampinen2019analytic]], Section 4).

![[The transfer benefit depends on the singular values and the input feature alignment of the two tasks]]

## Evidence and limits

The general bound is an upper bound, and its usefulness depends on the diversity parameter $\nu$: the bound is divided by $\nu$, so training tasks that cover only a slice of the representation make it weak. The assumptions are a common input distribution across the tasks ([[tripuraneni2020theory]], Section 2.1), realizability of the true representation and task functions in the chosen classes, and a bounded Lipschitz loss with Lipschitz task functions (Assumptions 1 and 2). The procedure freezes the learned representation on the new task; the paper says that extending the analysis to fine-tuning the representation is future work (Section 5), so the theorem is not a statement about fine-tuned models.

The fast rate in the linear model needs more of the data: the inputs of every task are [[Subgaussian task inputs|subgaussian after whitening]], each source covariance dominates the target covariance, the labels carry [[Gaussian label noise|Gaussian noise]] of mean zero and variance $\sigma^2$ that is independent of the input, the target task vector is drawn from a distribution that is not aligned with any direction more than average, and the sample sizes are in a range in which the source tasks have many more samples per task than the target ([[du2021fewshot]], Assumptions 4.1 to 4.4 and Theorem 4.1). The first term of the bound carries the ambient dimension $d$ over the pooled sample size $nT$, and the second carries the dimension $m$ of the representation over the new task's samples $n_0$. The source extends the analysis to a general low-dimensional representation class, to high-dimensional representations constrained in norm, and to two-layer ReLU networks (Theorems 5.1, 6.1 and 7.1), and in each case the representation is frozen for the new task.

The transfer benefit is a property of the analytic theory of deep linear networks, derived for training-aligned students in the limit of large input and output dimension ([[lampinen2019analytic]], Section 3.1 and Appendix D). The source plots the benefit for two rank-one teachers and reports that knowledge passes from a task of high signal-to-noise ratio to one of low ratio, that the benefit grows with the alignment of the input feature subspaces, and that a task of high ratio needs a well aligned partner for the transfer to be positive, since otherwise the second task interferes (Section 4). The paper reports that nonlinear networks reproduce these phenomena qualitatively (Section 4), and that randomly initialized students reach nearly the same optimal test risk as training-aligned ones, with a lag in the stopping time (Section 3.4).

Both statistical results are for a frozen representation: [[tripuraneni2020theory]] name the extension to fine-tuning as future work (Section 5), and each of the four settings of [[du2021fewshot]] fits the new task's head on the representation learned from the source tasks. The analysis of what adapting the representation does to the features is a separate theory, on [[Fine-tuning theory]].

## Relation to other ideas

The conditioning of the task vectors is the linear case of the general notion of task diversity ([[Task diversity]]; [[tripuraneni2020theory]], Section 3.3). The condition in [[lampinen2019analytic]] is a different one: the transfer benefit depends on the singular values of the two tasks and on the overlap of their input feature subspaces, which the paper calls the input feature subspace similarity matrix (Section 4), and the paper does not call it task diversity. Neither source connects the two conditions.

The gain is a statement about the sample complexity of a composite function class ([[tripuraneni2020theory]], Theorem 3; [[du2021fewshot]], Theorem 4.1), and it is the statistical counterpart of the empirical observation that pretrained features transfer, which is what [[Fine-tuning theory]] starts from. What the theory adds to that observation is the condition under which it holds: a new task benefits from the training tasks only in the directions those tasks use ([[tripuraneni2020theory]], Section 3.3).

What is open is stated by the sources themselves. [[tripuraneni2020theory]] name the relaxation of the common-design and realizability assumptions and the extension to fine-tuning as future work (Section 5), and [[du2021fewshot]] analyses the frozen representation in each of its four settings. A diversity condition that covers nonlinear task functions under a fine-tuned representation is not proved by the sources on this page.
