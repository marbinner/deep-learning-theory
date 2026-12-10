---
type: concept
summary: "How the width scalings chosen for initialization and learning rates decide which limit is reached."
home: "[[Training dynamics]]"
prerequisites: ["[[Lazy and rich regimes]]"]
frameworks:
  - "[[Neural tangent kernel]]"
  - "[[Mean-field limit]]"
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The width scalings of a network's weights, initialization and learning rate decide which infinite-width limit its training reaches: under the source's assumption that the nonlinearity is tanh or a smooth relu, a stable, nontrivial scaling reaches either a feature-learning limit or a kernel limit, never both.

**Parametrizations and scaling limits** is the study of which infinite-width limit the training of a wide network converges to, and how the choice of that limit is made: by three width-scaling exponents — the powers of the width by which each weight matrix is divided, by which its initialization variance is divided, and by which the learning rate is divided. [[yang2021feature]] calls this family of scalings the *abc-parametrization* and proves the *dynamical dichotomy*: under the source's assumption that the nonlinearity is tanh or a smooth relu, a stable, nontrivial abc-parametrization reaches either a feature-learning limit, in which the embedding of an input changes by an order-one amount as the width grows, or a kernel limit, in which training reduces to kernel gradient descent in function space — never both. The neural tangent parametrization is the kernel side of the dichotomy, the mean-field parametrization of one hidden layer the feature-learning side, and the maximal update parametrization ($\mu$P) of [[yang2022tensorprograms]] is a feature-learning parametrization in which every layer is updated as much as the width allows, so that hyperparameters tuned on a small model transfer to a large one. The sibling page [[Lazy and rich regimes]] describes the same two ends from the side of the output scale and the implicit bias; this page describes them from the side of the width scalings that select them.

## Intuition

A wide network has many parameters, and how the width enters their definition is a choice: the weight matrix of a layer can be divided by the width or not, its entries initialized with variance that shrinks with the width or not, and the learning rate can be held fixed or shrunk with it. The source's Eq. 5 states when these choices leave the function unchanged: under $a^{(l)} \leftarrow a^{(l)} + \theta$ and $\beta^{(l)} \leftarrow \beta^{(l)} - \theta$ alone, the function $f$ stays fixed but the parameter gradient scales by $n^{-\theta}$, which effectively gives layer $l$ its own learning rate; and under the further shift $c \leftarrow c - 2\theta$, which undoes the change in $W^{(l)}$ that the learning rate then applies, $f_t$ stays fixed for all times $t$ and inputs. What the choices change is everything about the dynamics: they decide how far the parameters move as the width grows, and with it whether the embedding of an input moves by an order-one amount or by a vanishing one.

> [!notation]
> - $\mu$ — the symbol the sources use for the Maximal Update Parametrization, written $\mu$P.

The reason the choice decides the limit is that the width enters two places with different powers. At initialization, the preactivation of a unit is a sum of many independent terms, so its size is set by the central limit theorem: the variance of the weights and the variance of the initialization combine so that the sum has order one — this is what *stability* asks of the exponents. During training, the source computes the one-step change of the parameters from the learning rate, the weight scaling and the gradients, and shows what the size of that change does to the embedding: in the standard parametrization at a learning rate of order $1/\sqrt{m}$ — in the linear MLP of its Section 5.1 — the logits blow up like $\Theta(\sqrt{m})$ after one step, while in the maximal update parametrization they stay of order one. What the source proves for the limit is [[A stable nontrivial parametrization of an MLP reaches either a feature-learning limit or a kernel limit]]: for a nontrivial stable abc-parametrization under the nonlinearity assumption, the stability inequalities of [[A stable abc-parametrization of an MLP keeps its activations bounded exactly when its stability exponent is non-negative]] include $r \ge 0$ (the source's Theorem 3.3), $r = 0$ gives feature learning and $r > 0$ the kernel regime (Theorems 3.6 and 3.8).

Two consequences make the choice matter in practice. First, a feature-learning limit must have its output vanish at initialization: the source's Corollary 3.10 says the function of any nontrivial stable feature-learning parametrization converges to zero, and the source's proposal for such a parametrization is to divide the logits by the square root of the width and use an order-one learning rate. Second, the standard parametrization — the default of the deep learning frameworks — is on the kernel side of the dichotomy at any learning rate that keeps it stable: its logits blow up unless the learning rate is of order $1/m$, and at that rate its exponent is positive and it does not learn features in the limit. The maximal update parametrization was proposed to fix exactly this, and its practical payoff is the stability of hyperparameters across width ([[yang2022tensorprograms]]).

## The smallest model that shows it

A single-hidden-layer network already shows the whole mechanism. With the neural tangent scaling — the weight matrix of the output layer divided by $\sqrt{m}$, the first layer undivided, no shrinking initialization and a learning rate of order one — the source computes that the change of the embedding after one step is of coordinate size $1/\sqrt{m}$: the embedding freezes, and the training dynamics are kernel gradient descent in the neural tangent kernel. The mean-field scaling of the same network — the first layer's weights divided by $\sqrt{m}$ with the initialization variance divided by $m$ and the learning rate of order one — makes the change of the embedding of coordinate size one after one step, and the feature kernel changes: the limit is a feature-learning one. The two scalings differ only in the width powers of the parameters and the learning rate, and that difference is the difference between the kernel and the feature-learning limit.

The same mechanism shows what stability forbids. If the learning rate is of order one on top of the standard parametrization, the source shows the logits blow up after one step: it proves blowup whenever the learning rate grows faster than $1/m$, and computes that at a learning rate of order one the logits satisfy $f_1 = f - \Theta(m^{1-c})$, of order $m$; the $\Theta(\sqrt{m})$ rate the source computes after one step is at learning rate $1/\sqrt{m}$, in the linear MLP of its Section 5.1. The source works this out for the standard parametrization in its Theorem 4.1: the learning rate must be of order $1/m$ to keep the logits bounded, and at that rate the exponent is positive and the parametrization is in the kernel regime.

## Formal statement

The two ends are the two limits this page is about. The kernel end is exactly solvable: the tangent kernel of a wide network converges at initialization,

![[The tangent kernel of a wide network converges to a deterministic limit at initialization]]

stays constant during training,

![[The neural tangent kernel stays constant during training in the infinite-width limit]]

and the trained wide network is the kernel regression predictor:

![[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]

![[Gradient flow on a network follows kernel gradient descent with its tangent kernel]]

The feature-learning end is the mean-field limit:

![[Gradient descent in the mean-field limit reaches the target]]

The output scale is a third way to write the same scaling — [[chizat2019lazy]] shows that for a $q$-homogeneous model, multiplying the initialization by $\lambda$ is equivalent to multiplying the output scale $\alpha$ by $\lambda^q$, so a large output scale is the lazy regime and the scale of the initialization is its mirror:

![[Scaling the output of a model makes its gradient flow track the linearization]]

![[The scale of the initialization sets the implicit bias of a diagonal linear network]]

![[Finite-width networks follow the dynamics of their linearization]]

What selects between the limits is the width scaling. The stability exponent and the stability condition are:

![[Stability exponent]]

![[Stable abc-parametrization]]

![[Feature learning (definition)]]

and the two theorems of the source that decide the limit:

![[A stable abc-parametrization of an MLP keeps its activations bounded exactly when its stability exponent is non-negative]]

![[A stable nontrivial parametrization of an MLP reaches either a feature-learning limit or a kernel limit]]

## Evidence and limits

The dichotomy is proved for multilayer perceptrons trained by stochastic gradient descent with batch size one, under the source's Assumption 3.1 on the nonlinearity (tanh or a smooth relu): the authors write that abc-parametrizations and their results extend to arbitrary neural architectures in their Appendix C, but they prove the limits and the dichotomy only for MLPs in the main text, and the linear counterexample after their Corollary 3.9 — a one-hidden-layer linear network in which only the first layer is trained — shows the assumption on the nonlinearity is needed. The empirical side is the source's own experiments: on Omniglot with first-order MAML and on Word2Vec, the maximal update limits outperform both the neural tangent kernel baselines and finite-width networks, the finite-width networks approaching the infinite-width performance as the width grows; and [[yang2022tensorprograms]] verify the hyperparameter stability empirically, on Transformers and ResNets, with transfers that beat published BERT-large and 6.7B GPT-3 numbers. The stability of hyperparameters in $\mu$P is measured, not proved: the theory behind it is that of [[yang2021feature]], whose proofs cover MLPs and stochastic gradient descent, and the Adam version of the parametrization in [[yang2022tensorprograms]] is derived by a heuristic the authors defer to a follow-up paper. The feature-learning definition is a property of the infinite-width limit, not of downstream accuracy: the source stresses that its statements are about the $m \to \infty$ limit and do not contradict the feature learning seen in finite-width standard-parametrization networks.

## Relation to other ideas

- [[Lazy and rich regimes]] describes the same two ends from the side of the output scale $\alpha$ and the implicit bias; this page is the width-scaling side of the same distinction, and the two scales are the same condition written differently ([[chizat2019lazy]]: for a homogeneous model, scaling the output by $\alpha$ and scaling the initialization by a power of $\alpha$ give the same dynamics).
- [[Neural tangent kernel]] is the kernel of the kernel side of the dichotomy; [[Mean-field limit]] is the feature-learning limit of one hidden layer.
- [[Maximal update parametrization]], planned, will collect the scaling itself: the exponents of [[yang2021feature]] and the hyperparameter transfer of [[yang2022tensorprograms]]. This page frames it as the feature-learning point of the abc family; that page is about the scaling and what it buys in practice.
- [[Lazy training]], planned, collects the output-scale criterion $\kappa \ll 1$ of [[chizat2019lazy]]: the lazy regime is the large-$\alpha$ end of the family, and the source of this page notes that "lazy training" and "active training" intuitively correspond to the kernel and feature-learning regimes of its classification (its Section 2, on Chizat & Bach); the source does not relate the stability exponent to the lazy regime.
- [[Implicit bias of gradient descent]]: the scale of the initialization selects the implicit bias, as in the diagonal linear network; the width scalings of this page select which limit the bias is computed in.