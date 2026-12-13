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
> The implicit bias of an optimizer is a property of the optimizer: on the same realizable data, mirror descent, steepest descent in another norm, and AdaGrad each converge to a different interpolator, and Adam does not converge to the maximum-margin direction that gradient descent selects.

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

In classification of separable data, gradient descent with the exponential loss converges in direction to the maximum-margin separator of the Euclidean ball [[soudry2018implicit]]. Steepest descent in a norm $\lVert \cdot \rVert$ converges in direction to the maximum-margin separator of the unit ball of that norm, which is a different separator for a norm that is not Euclidean [[gunasekar2018characterizing]]. Adam, on the data set of the source's experiment, converges to a zero-training-error solution that is not the maximum-margin direction [[soudry2018implicit]]. Three optimizers, on data of the kind each source studies, give three answers: gradient descent and steepest descent in a norm to the maximum-margin separator of their ball, Adam to a different zero-error solution.

## Formal statement

The statements below make the dependence precise. The first two are theorems about mirror descent and steepest descent; the third is the empirical observation that started the question; the fourth shows that the depth of a factorization is itself part of the update rule's geometry.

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

### Depth as part of the geometry

The update rule also includes the parameterization. In a deep matrix factorization, the singular values of the product matrix grow at rates that depend on the depth of the factorization, so the depth changes which solutions the dynamics favour [[arora2019implicit]].

![[Depth makes the singular values of a deep matrix factorization grow at depth-dependent rates]]

### Momentum inside a mirror geometry

Adding momentum to mirror descent does not change the direction the mirror geometry selects. Yang et al. prove that on separable linear classification, normalized momentum mirror flow and descent with any momentum parameter below one converge in direction to the maximum-margin direction of the mirror norm — the same direction normalized mirror descent without momentum selects, at the same rates — so within a geometry the potential sets the bias and the momentum changes only the trajectory and the constants [[yang2026implicit]].

![[Normalized momentum mirror flow converges to the maximum-margin direction of the mirror geometry]]

![[Normalized momentum mirror descent selects the same maximum-margin direction as momentum-free descent]]

The rates are the part of the bias that the update rule does change: they carry the homogeneity degree of the mirror potential and the step-size exponent together, and the variant that averages the raw gradients before normalizing them — the order Muon follows — selects the same direction for the logistic and exponential losses but with a slower Bregman rate at degree two and step exponent below one half [[yang2026implicit]].

> [!notation]
> - $\psi$ — on this page, the mirror potential: the strongly convex potential of [[Mirror descent]] in the mirror-descent paragraph above, and the smoothed absolutely homogeneous potential of [[Absolutely homogeneous smoothed mirror potential]] in the momentum subsection; the two are the same kind of object, and the second is the first smoothed.

## Evidence and limits

The theorems of [[gunasekar2018characterizing]] are proved for linear predictors; the paper states them for linear models and studies the factorized case separately [[gunasekar2018characterizing]]. The mirror descent theorem needs the data to be realizable and the loss to have a unique finite root, so the squared loss is covered and the logistic loss is not [[gunasekar2018characterizing]]. The steepest descent theorem needs the exponential loss and separable data, and the AdaGrad theorem the same; both are stated for full-batch updates [[gunasekar2018characterizing]].

The momentum theorems are proved for a linear predictor, a smoothed mirror potential — the base potential is covered only through an error of the order of the smoothing parameter — and full-batch updates; minibatch training, multiclass classification and non-separable data are left open by the source, and its two-layer network results are experiments rather than theorems [[yang2026implicit]].

The Adam observation is a single experiment on a small synthetic data set, reported as a figure rather than a theorem [[soudry2018implicit]]. It shows that the bias can change; it does not say what Adam selects, and the paper leaves the characterization of the bias of adaptive methods open [[soudry2018implicit]]. The AdaGrad theorem answers that question for AdaGrad but not for Adam, whose bias the sources of this page do not characterize.

The steepest descent theorem has a limit of its own: the norm must be fixed for the whole run, the step-size bound depends on the loss as it falls, and the loss is the exponential loss [[gunasekar2018characterizing]]. Its robustness to the step size is a property of that loss: for a loss with a unique finite root the paper shows by example that the step size changes the limit of a general steepest descent even as it goes to zero [[gunasekar2018characterizing]], so mirror descent's robustness to the step size is not shared by steepest descent in a general norm or by AdaGrad, as the same paper shows.

None of the statements says which of the selected solutions generalizes better. That is a separate question, and the sources do not answer it: Gunasekar et al. say that whether a selected solution is good for prediction is separate from the bias that selects it [[gunasekar2017implicit]].

## Relation to other ideas

The page [[Implicit bias of gradient descent]] is the special case of this one where the optimizer is gradient descent: it collects the minimum-norm, maximum-margin and low-rank selections that gradient descent makes. [[Implicit regularization of SGD]] is the question of what the noise of stochastic gradients adds to the bias, which the full-batch theorems above do not cover.

The selected solutions are objects of independent interest: [[Minimum-norm interpolation]] is the least-squares selection of gradient descent, and [[Maximum-margin classifier]] the classification selection, which the steepest descent theorem generalizes from the Euclidean ball to the unit ball of any norm. The matrix-factorization selection is [[Implicit bias in matrix factorization]], and its conjectured form is [[Factorized gradient flow converges to the minimum nuclear norm solution]].

The assumptions [[Mirror descent]], [[Steepest descent in a norm]], [[AdaGrad]], [[Realizable training data]] and [[Loss with a unique finite root]] name the parts of the setup each theorem restricts; the page [[Implicit bias of gradient descent]] names the parts the gradient descent results restrict.
