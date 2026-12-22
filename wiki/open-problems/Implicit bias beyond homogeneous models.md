---
type: open-problem
summary: "What gradient descent selects in networks with normalization, skip connections and attention."
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a network with normalization layers, residual connections or attention, trained by gradient descent on separable data with no explicit regularization, which point of the loss surface do the iterates converge to, and which quantity of the setup does that point minimize?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own: what is missing is a statement of *which* quantity the training rule of a non-homogeneous architecture selects, precise enough that two architectures could be told apart by it. The pieces exist one by one — for homogeneous networks the selected point is the maximum-margin one of the [[maximum-margin problem for homogeneous networks]], and for networks with normalization layers the limit is the minimizer of the spherical sharpness, which in linear regression with batch normalization solves the minimum-norm interpolation problem — but no source states a single statement that covers the architectures used in practice, and the wiki does not either.

What is agreed is the shape of the answer. A network that is homogeneous in its parameters has a scale invariance, and gradient descent on separable data with no explicit regularization uses that scale to grow the parameters without changing the function, so what converges is a direction, and the direction is one that satisfies the Karush–Kuhn–Tucker conditions of a margin problem, not necessarily its maximizer. The writer's reading of the three architectures on this page: each breaks that shape somewhere. Normalization layers make the loss scale-invariant, so the norm of the weights carries no information and the margin problem has to be restated on the sphere; residual connections leave an error term in the output that grows more slowly than the output itself (the near-homogeneity of [[cai2025implicit]]); attention has its own parameterization, so the same layer has two different biases depending on how it is written (its conclusion: "gradient descent exhibits different implicit regularization behavior under different parametrizations of the attention weights"). The question the page asks is what replaces the maximum-margin problem in each case, and whether one statement covers all three.

## What is known

For homogeneous networks trained by gradient flow or gradient descent, the problem that the limit points solve to first order is known. On [[linearly separable data]] with a smooth decreasing loss with an exponential tail, gradient descent on a linear predictor converges in direction to the maximum-margin classifier:

![[Gradient descent on separable data converges to the maximum-margin direction]]

and the same holds for homogeneous networks, where the limit point satisfies the Karush–Kuhn–Tucker conditions of the maximum-margin problem:

![[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]]

For other optimizers the problem is the same with another norm, and less is proved even for homogeneous networks. Steepest descent in any norm, with infinitesimal steps, has the same guarantee as gradient flow ([[Limit directions of normalized steepest descent flow on homogeneous networks are KKT points of the margin problem in its norm]]). For Muon and for Adam without a stability constant the limit is characterized only for networks that are continuously differentiable, and only if the direction of the parameters is assumed to converge ([[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm]]; [[A converging run of Adam without a stability constant points to a KKT point of the infinity-norm margin problem]]). Whether it converges is open. So a statement for a network with normalization, skip connections or attention would have to name the optimizer as well as the architecture, and the source of these theorems lists non-homogeneous models with optimizers other than gradient descent among its open questions [[gronich2026implicit]].

Skip connections. A network with residual connections is not homogeneous: its output has a dominant homogeneous part plus an error term that grows more slowly than the output. For this class the margin analysis extends. Under the [[Near-homogeneous network]] and [[Strong separability condition]] conditions, gradient flow on the exponential loss has a modified margin that increases and iterates that converge in direction; the KKT part of the claim needs the added [[Weak-homogeneous gradient]] condition, and then the limit satisfies the Karush–Kuhn–Tucker conditions of the margin maximization problem of the homogenized network:

![[Gradient flow on a near-homogeneous network converges to a KKT point of a margin maximization problem]]

The paper's worked example is a two-layer network with residual connections and leaky-ReLU activations, for which gradient flow from zero initialization reaches the strong separability condition; the class covers the residual connections and the non-homogeneous activations the paper names.

Normalization layers. A normalization layer makes the loss scale-invariant, so the parameter norm no longer measures anything and the margin problem has to be restated. For gradient descent with weight decay on a scale-invariant loss, the iterates enter the edge of stability and then follow a sharpness-reduction flow on the manifold of minimizers that lowers the spherical sharpness; in linear regression with batch normalization the flow converges to the minimizer of the spherical sharpness, and its coefficients solve the minimum-norm interpolation problem, although the mechanism is the sharpness reduction and not the weight decay:

![[Normalized gradient descent at the edge of stability reduces the sharpness]]

The experiments of [[lyu2022sharpness]] show the spherical sharpness falling while the test accuracy rises on VGG-11 and ResNet-20 with batch normalization, and its ablations show that removing either the normalization or the weight decay removes the effect.

Attention. A one-layer attention layer with a linear head on separable data has its own margin problem, the [[Attention support vector machine problem]], and the parameterization decides which norm the limit minimizes:

![[Regularized gradient descent on a self-attention layer converges to an attention max-margin solution]]

For gradient descent itself the convergence is in direction and with an explicit rate:

![[Gradient descent on a self-attention layer converges in direction with an explicit rate]]

which direction gradient descent reaches from a given initialization is open in the general case:

![[Large dimension makes gradient descent on attention globally optimal]]

For gradient flow on the exponential loss with key and query trained separately, the conclusion is proved under conditions that are not those of the conjecture. With diagonal weights, under equal non-optimal scores, a small initial loss, an initialization fixed by two equations rather than drawn at random, and the assumption that the margin-normalized limit exists:

![[Gradient flow on a one-layer attention model with diagonal weights reaches a global solution of the diagonal attention SVM]]

and with general weights, under the same conditions plus exactly orthogonal optimal tokens and queries and an initialization aligned with the data, which the flow preserves:

![[Gradient flow on a one-layer attention model with aligned key and query weights reaches a global solution of the attention SVM]]

What the trained transformer computes as a whole is not characterized by any of these. The closest results are empirical: the Hessian sharpness of a two-layer transformer on WikiText-2 rises to $2/\eta$ and hovers at it, as for every other architecture measured, although the early training does not track the gradient flow trajectory;

![[Full-batch gradient descent reaches the edge of stability]]

and the parameter norm of transformer language models grows like the square root of the step count, as [[merrill2021effects]] measures; with the norm diverging the network approaches a saturated network with step-function activations, whose reduced capacity the same paper reads off from automata constructions, under assumptions it states. The saturation statement is a limit under those assumptions, not a finite-time guarantee for a trained model.

## What a solution would have to show

A solution would state, for a named architecture with normalization layers, residual connections or attention, trained by gradient descent on separable data with no explicit regularization, a quantity of the setup — a margin, a norm, a sharpness — that the iterates minimize or maximize, and prove that the iterates converge to its optimum. Concretely, the pieces a proof would have to connect:

- For a network with residual connections, a margin problem stated on the network as trained, not on its homogenization: the KKT limit of the near-homogeneous analysis is that of the homogenized network, and no source relates the two.
- For a network with normalization layers, a statement that does not need weight decay: the sharpness-reduction result requires it, and its ablations show the effect disappears without it, while the margin results require no explicit regularization at all.
- For attention, a statement about the full model: the margin results cover a one-layer attention with a fixed linear head, and the conjecture about which direction gradient descent reaches is open even there.
- For the optimizers that train these architectures in practice, the norm in which the selected quantity is measured. For homogeneous networks it changes from the Euclidean norm to the $\ell_\infty$ norm for Adam and to a spectral norm for Muon, under the assumption that the direction converges. The results above for skip connections, normalization layers and attention are about gradient flow, gradient descent and the regularized path.
- One statement that covers all three, naming the part of the setup each architecture breaks: the scale invariance of normalization, the slow-growing homogeneous part of the residual network, the parameterization of the attention layer. (The writer's framing: no source states this question, as the page says above.)

The experiments that would test a candidate statement are the ones the sources already run: track the proposed quantity along training and check that it is monotone or extremal at the limit, as the margin, the spherical sharpness and the softmax saturation rate are in their sources.

## Approaches tried

The regularized path. Minimize the training loss plus a penalty that shrinks to zero, and read the limit of the minimizers. This gives the maximum-margin results for homogeneous networks and the attention result of the one-layer analysis, and it separates the parameterizations: the attention matrix gives the Frobenius norm and the key-query factorization the nuclear norm. Its limit is the global geometry of the problem, so it says nothing about which locally-optimal direction gradient descent reaches from a given initialization.

The margin method. Show that a smoothed normalized margin increases once the training loss is small, that the iterates converge in direction, and that the limit satisfies the Karush–Kuhn–Tucker conditions of a margin problem. This is the method of the homogeneous results and of the near-homogeneous extension; for non-homogeneous networks it needs the strong separability condition, which the source states is necessary for a generic near-homogeneous model to exhibit implicit bias, and illustrates with a one-dimensional example in which, without it, the gradient flow stays at a non-positive parameter and the loss never falls below one.

The edge-of-stability analysis. For scale-invariant losses, analyze what gradient descent does after the sharpness reaches $2/\eta$: it oscillates across the manifold of minimizers and moves along it in a direction that decreases the sharpness. This is the only approach that covers normalization layers with a finite step size, and it needs weight decay to keep the trajectory on the manifold; the sharpness-reduction flow it produces is a statement about the spherical sharpness, not about a norm.

The saturation limit. Let the parameter norm diverge and read off the network the iterates approach: for transformers, a saturated network with step-function activations, whose reduced capacity is describable with formal languages and automata. This approach says what the network becomes, not what it learns, and the square-root norm growth it explains is empirical.