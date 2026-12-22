---
type: concept
summary: "Among the solutions that fit the data, the optimizer selects one: steepest descent in other norms and adaptive methods select different ones from gradient descent, so the implicit bias depends on the algorithm."
home: "[[Generalization]]"
prerequisites: ["[[Implicit bias of gradient descent]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The implicit bias of an optimizer is a property of the optimizer: on the same realizable data, mirror descent, steepest descent in another norm, and AdaGrad each converge to a different interpolator. For Adam the answer depends on the small constant in its denominator. With the constant and a small step size, full-batch Adam on separable data ends in the maximum-margin direction that gradient descent selects. Without it, and for Muon, a run on a smooth homogeneous network that converges in direction ends in the direction of a stationary point of a margin problem whose norm belongs to the optimizer.

A training problem with more parameters than examples and realizable data has many solutions that fit the data exactly, and the optimizer chooses among them; that choice is the [[Implicit bias|implicit bias]] of the optimizer. [[Implicit bias of gradient descent]] collects what gradient descent selects: the minimum-norm solution of least squares, the maximum-margin direction on separable classification data, the low-rank solutions of matrix factorization. Those results are statements about one algorithm. This page is about the algorithm as a variable: which parts of a bias come from the data and the loss, and which parts come from the update rule itself.

The question is old in the theory of optimization and recent in deep learning. The implicit bias of gradient descent was made precise for separable classification data by Soudry et al. [[soudry2018implicit]]; the same paper already observed that adaptive methods change the bias, and left the question open [[soudry2018implicit]]. Gunasekar et al. addressed it for a family of optimizers: mirror descent and steepest descent in a norm get a characterization, while AdaGrad's bias is shown to depend on the initial conditions and the step size [[gunasekar2018characterizing]]. Their answer depends on the loss. For a loss with a unique finite root, such as the squared loss, mirror descent selects the interpolator of smallest Bregman divergence to the initialization whatever the step sizes, while steepest descent in a general norm selects a point that depends on the step size, and even in the limit of an infinitesimal step size does not select the point closest to the initialization [[gunasekar2018characterizing]]. For a strictly monotone loss, such as the exponential loss, the initial conditions are nullified for steepest descent, which converges in direction to the maximum-margin separator of the unit ball of its norm for every bounded step size below the paper's explicit bound, but not for AdaGrad, whose limit direction still depends on the initialization and the step size [[gunasekar2018characterizing]].

## Intuition

![[Implicit bias]]

The implicit bias of an optimizer lives in its update rule. Gradient descent on an underdetermined least squares problem moves only in the row space of the data, so from zero initialization it ends at the minimum-norm solution [[hastie2022surprises]]: every iterate is a sum of past gradients, which lie in the row space, and the minimum-norm interpolator is the only solution there.

Change the geometry and the answer changes, and the loss decides how far the answer travels. Steepest descent in a norm takes the step of smallest norm that decreases the loss the most; the size of a step is measured in that norm, and with the exponential loss the limit of the normalized weight vector is the separator of the largest margin that the unit ball of the norm allows, for every bounded step size below the paper's explicit bound [[gunasekar2018characterizing]]. Mirror descent measures progress by a Bregman divergence and, on realizable data with a loss that has a unique finite root, converges to the interpolator closest to the initialization in that divergence, whatever the step sizes [[gunasekar2018characterizing]]. AdaGrad rescales each coordinate by the square root of the gradients it has accumulated so far, so its updates depend on the whole run; the accumulated quantities stay bounded, and the limit direction keeps a non-vanishing dependence on the initialization, the initial preconditioner and the step size [[gunasekar2018characterizing]]. Soudry et al. observed the same kind of dependence experimentally before the theory existed: Adam on separable data converges to a zero-training-error solution that is not the maximum-margin direction [[soudry2018implicit]].

What the examples share is that the selected solution depends on the update rule and on the loss, not of the data alone: the paper's characterizations differ between losses with a unique finite root and strictly monotone losses [[gunasekar2018characterizing]].

## The smallest model that shows it

The smallest setting that shows the difference is linear least squares with more parameters than samples, where the set of interpolators is an affine subspace, and linear classification of separable data, where the loss has no finite minimizer and the direction of the weight vector is the object of interest. Both are studied by the sources of this page [[gunasekar2018characterizing]] [[soudry2018implicit]].

In least squares, gradient descent from zero converges to the interpolator of smallest Euclidean norm, because every update lies in the row space of the data and the minimum-norm interpolator is the only one there [[hastie2022surprises]]. Mirror descent with respect to a strongly convex potential $\psi$ converges to the interpolator of smallest Bregman divergence to the initialization [[gunasekar2018characterizing]]. The two answers agree when the potential is the squared Euclidean norm and the initialization is zero; for other potentials or initializations the interpolator the theorem selects is the one of smallest divergence to that initialization, which is generally a different point.

In classification of separable data, gradient descent with the exponential loss converges in direction to the maximum-margin separator of the Euclidean ball [[soudry2018implicit]]. Steepest descent in a norm $\lVert \cdot \rVert$ converges in direction to the maximum-margin separator of the unit ball of that norm, which is a different separator for a norm that is not Euclidean [[gunasekar2018characterizing]]. Adam, on the data set of the source's experiment, converges to a zero-training-error solution that is not the maximum-margin direction [[soudry2018implicit]]. Three optimizers, on data of the kind each source studies, give three answers: gradient descent and steepest descent in a norm to the maximum-margin separator of their ball, Adam to a different zero-error solution. The answer for Adam is disputed, as the section on Adam below says.

## Formal statement

The statements below make the dependence precise. They start with linear predictors: theorems about mirror descent, steepest descent and AdaGrad, and what is observed and proved about Adam. Then come the depth of a factorization, which is itself part of the update rule's geometry, and momentum. Last come the optimizers of deep learning, Adam and Muon, on homogeneous networks.

### Mirror descent selects by Bregman divergence

On realizable data with a loss with a unique finite root, mirror descent with respect to any strongly convex potential converges to the interpolator of smallest Bregman divergence to the initialization, whatever the step sizes, provided the iterates converge to a global minimum [[gunasekar2018characterizing]].

![[Mirror descent converges to the minimum Bregman divergence interpolator]]

The step-size sequence does not enter the conclusion. This is the robust half of the story: for mirror descent the bias is a property of the geometry (the potential $\psi$) and of the initialization, not of the schedule.

### Steepest descent selects the margin of its own ball

On separable data with the exponential loss, steepest descent in any norm converges in direction to the maximum-margin separator of the unit ball of that norm, provided the step sizes are bounded by a constant and by the loss as it falls [[gunasekar2018characterizing]].

![[Steepest descent in a norm converges to the maximum-margin separator of its ball]]

The limit depends on the norm: the Euclidean norm gives the maximum-margin separator of [[Maximum-margin classifier]], and the $\ell_1$ norm gives a different one. This robustness is a property of the strictly monotone loss: for a loss with a unique finite root the paper shows by example (the squared loss with the $\ell_{4/3}$ norm) that steepest descent converges to a global minimum that depends on the step size, and that even in the limit $\eta \to 0$ the limit is not the point of smallest norm among the interpolators [[gunasekar2018characterizing]].

### AdaGrad's limit keeps the initialization

AdaGrad rescales each coordinate by the square root of the sum of the squared gradients accumulated so far, so its update at step $t$ depends on every gradient before it. For separable data with the exponential loss the components of that accumulated matrix stay bounded, and the paper concludes that the initial conditions and the step size keep a non-vanishing contribution to the limit direction [[gunasekar2018characterizing]].

![[AdaGrad on separable data has a limit direction that depends on the initialization and the step size]]

This is the theorem that answers the question Soudry et al. left open: the bias of an adaptive method is not a robust property of the data and the loss alone [[soudry2018implicit]] [[gunasekar2018characterizing]].

### Adam on separable data

Soudry et al. report that Adam, trained on a separable data set, converges to a zero-training-error solution that is not the maximum-margin direction, while gradient descent on the same problem converges to it [[soudry2018implicit]].

![[Adam on separable data does not converge to the maximum-margin direction]]

The observation is empirical: it is one data set and one run, and the paper does not characterize the direction Adam selects.

A later paper disputes it. Wang et al. repeated the experiment and found that the angle between Adam's direction and the maximum-margin direction was still falling when the run ended. They also prove that Adam reaches that direction, if the step size is small enough and if its denominator contains a positive constant, as it does in practice ([[wang2022does]], Theorem 4, Remark 7 and Appendix F.1.2).

![[Full-batch Adam with a stability constant converges to the Euclidean maximum-margin direction on separable data]]

Without the constant the answer changes. That case is in the last part of this section.

### Depth as part of the geometry

The update rule also includes the parameterization. In a deep matrix factorization, the singular values of the product matrix grow at rates that depend on the depth of the factorization, so the depth changes which solutions the dynamics favour [[arora2019implicit]].

![[Depth makes the singular values of a deep matrix factorization grow at depth-dependent rates]]

### Momentum inside a mirror geometry

Adding momentum to mirror descent does not change the direction the mirror geometry selects. Yang et al. prove that on separable linear classification, normalized momentum mirror flow and descent with any momentum parameter below one converge in direction to the maximum-margin direction of the mirror norm — the same direction normalized mirror descent without momentum selects, at the same rates — so within a geometry the potential sets the bias and the momentum changes only the trajectory and the constants [[yang2026implicit]].

![[Normalized momentum mirror flow converges to the maximum-margin direction of the mirror geometry]]

![[Normalized momentum mirror descent selects the same maximum-margin direction as momentum-free descent]]

The rates are the part of the bias that the update rule does change: they carry the homogeneity degree of the mirror potential and the step-size exponent together, and the variant that averages the raw gradients before normalizing them — the order Muon follows — selects the same direction for the logistic and exponential losses but with a slower Bregman rate at degree two and step exponent below one half [[yang2026implicit]].

### Adam and Muon on homogeneous networks

On a network the question is the same as for a linear predictor: which margin does the optimizer make large? Gronich and Vardi answer it for Adam and Muon in an idealized setting [[gronich2026implicit]]. The network is homogeneous and continuously differentiable in its parameters, the steps are infinitesimal, the learning rate vanishes, and Muon orthogonalizes exactly. Each optimizer then has a norm of its own. For Muon it is the largest spectral norm of a weight matrix:

![[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm]]

For Adam it is the $\ell_\infty$ norm, the norm of [[sign descent]]:

![[A converging run of Adam without a stability constant points to a KKT point of the infinity-norm margin problem]]

Both theorems start from an assumption about the run itself: [[Normalized parameters converge to a direction of positive margin|the direction of the parameters converges, to a limit with a positive margin]]. They say where a run that converges ends. They do not say that a run converges, and they give no time by which it is near the limit. The paper names the convergence as an open question. For steepest descent without momentum the assumption is not needed ([[Limit directions of normalized steepest descent flow on homogeneous networks are KKT points of the margin problem in its norm]]).

The answer for Adam depends on a constant that looks harmless. In practice Adam adds a small number to its denominator, and this theorem has none. With the constant, and a linear predictor, the limit is the $\ell_2$ maximum-margin direction, as the theorem in the section on Adam above says. The reason is that the gradients tend to zero and in the end fall below any constant, which then sets the scale of every coordinate alike. Read together, the $\ell_\infty$ answer is an idealization of runs that stop while the gradients are still far above the constant, and the $\ell_2$ answer is the limit after that. Neither theorem says how long either part lasts.

In small experiments the order of the margins is the one that the theorems suggest. Networks were trained to a loss of $10^{-8}$ on subsets of MNIST and CIFAR-10, and each optimizer ended with a larger margin in its own norm than the optimizers of the other norms ([[Small homogeneous networks trained by different optimizers reach the largest margin in the norm of their own optimizer]]).

> [!notation]
> - $\psi$ — on this page, the mirror potential: the strongly convex potential of [[Mirror descent]] in the mirror-descent paragraph above, and the smoothed absolutely homogeneous potential of [[Absolutely homogeneous smoothed mirror potential]] in the momentum subsection; the two are the same kind of object, and the second is the first smoothed.

## Evidence and limits

The theorems of [[gunasekar2018characterizing]] are proved for linear predictors; the paper states them for linear models and studies the factorized case separately [[gunasekar2018characterizing]]. The mirror descent theorem needs the data to be realizable and the loss to have a unique finite root, so the squared loss is covered and the logistic loss is not [[gunasekar2018characterizing]]. The steepest descent theorem needs the exponential loss and separable data, and the AdaGrad theorem the same; both are stated for full-batch updates [[gunasekar2018characterizing]].

The momentum theorems are proved for a linear predictor, a smoothed mirror potential — the base potential is covered only through an error of the order of the smoothing parameter — and full-batch updates; minibatch training, multiclass classification and non-separable data are left open by the source, and its two-layer network results are experiments rather than theorems [[yang2026implicit]].

The Adam observation is a single experiment on a small synthetic data set, reported as a figure rather than a theorem [[soudry2018implicit]]. It does not say what Adam selects, and the paper leaves the characterization of the bias of adaptive methods open [[soudry2018implicit]]. By the rerun of Wang et al. it does not show a different limit either: the run had not converged, and at its learning rate gradient descent also stopped short of the maximum-margin direction [[wang2022does]]. The AdaGrad theorem answers the question for AdaGrad. For Adam there are two answers. With the constant in the denominator it is the $\ell_2$ maximum-margin direction, proved for a linear predictor and full batches [[wang2022does]]. Without the constant it is a stationary point of the $\ell_\infty$ margin problem, if the run converges in direction [[gronich2026implicit]].

The steepest descent theorem has a limit of its own: the norm must be fixed for the whole run, the step-size bound depends on the loss as it falls, and the loss is the exponential loss [[gunasekar2018characterizing]]. Its robustness to the step size is a property of that loss: for a loss with a unique finite root the paper shows by example that the step size changes the limit of a general steepest descent even as it goes to zero [[gunasekar2018characterizing]], so mirror descent's robustness to the step size is not shared by steepest descent in a general norm or by AdaGrad, as the same paper shows.

The theorems on Adam and Muon carry four limits. They assume that the direction converges. They are about infinite time and give no rate. They need a learning rate that vanishes at a speed set by the order of homogeneity, and a network without the kinks of ReLU. And for a network the limit is a stationary point of the margin problem, which need not have the largest margin [[gronich2026implicit]]. The experiments compare optimizers with each other and do not test how close a run comes to the largest possible margin.

The proofs also need an update that comes close to steepest descent in some norm. Muon gives every singular direction of its momentum the same weight. On GPT-2, updates with pseudo-random or inverted weights reach nearly the same validation loss ([[Random or inverted singular values in place of Muon's equal ones give nearly the same validation loss on GPT-2]]), and such updates are steepest descent in no norm that rotations leave unchanged ([[Steepest descent in a unitarily invariant norm keeps the order of the gradient's singular values]]). No source of this page says which solution they select. An equal loss does not show that it is the same one.

None of the statements says which of the selected solutions generalizes better. That is a separate question, and the sources do not answer it: Gunasekar et al. say that whether a selected solution is good for prediction is separate from the bias that selects it [[gunasekar2017implicit]].

## Relation to other ideas

The page [[Implicit bias of gradient descent]] is the special case of this one where the optimizer is gradient descent: it collects the minimum-norm, maximum-margin and low-rank selections that gradient descent makes. [[Implicit regularization of SGD]] is the question of what the noise of stochastic gradients adds to the bias, which the full-batch theorems above do not cover.

The selected solutions are objects of independent interest: [[Minimum-norm interpolation]] is the least-squares selection of gradient descent, and [[Maximum-margin classifier]] the classification selection, which the steepest descent theorem generalizes from the Euclidean ball to the unit ball of any norm. The matrix-factorization selection is [[Implicit bias in matrix factorization]], and its conjectured form is [[Factorized gradient flow converges to the minimum nuclear norm solution]].

The assumptions [[Mirror descent]], [[Steepest descent in a norm]], [[AdaGrad]], [[Realizable training data]] and [[Loss with a unique finite root]] name the parts of the setup each theorem restricts; the page [[Implicit bias of gradient descent]] names the parts the gradient descent results restrict.
