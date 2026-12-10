---
type: concept
summary: "Finite step sizes make gradient descent follow a modified loss that penalizes large gradients."
home: "[[Training dynamics]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Gradient flow (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The discrete steps of gradient descent with step size $\eta$ lie, to higher order in $\eta$, on the gradient flow of a modified loss that is the training loss plus a penalty proportional to the squared gradient norm.

**Implicit gradient regularization** is the regularization that the discreteness of gradient descent induces by itself: because each step of [[Gradient descent (definition)|gradient descent]] leaves the exact continuous path of steepest descent, the trajectory follows instead the [[Gradient flow (definition)|gradient flow]] of a loss that differs from the training loss by a penalty on the size of the gradient ([[Backward error analysis of gradient descent]]). The name comes from Barrett and Dherin, who calculated the penalty by backward error analysis of numerical integration and read it as a bias towards flat minima, where test errors are small and solutions are robust to parameter noise ([[barrett2021implicit]]). It sits with the other implicit biases of optimization: it says what the algorithm prefers among the many parameter values that fit the data, without any penalty being added to the objective ([[Implicit bias of gradient descent]]).

## Intuition

Gradient descent moves in discrete steps along the gradient of the loss, so after each step it stands off the exact path of steepest descent. Backward error analysis asks instead which continuous flow the discrete steps land on exactly, and finds that they land on the flow of a *modified* loss: the training loss plus a penalty that grows with the squared gradient norm. The steps of gradient descent follow this modified flow more closely than they follow the flow of the original loss. The penalty is implicit — nothing adds it to the objective — and its strength grows with the step size, so a larger step size makes gradient descent avoid regions where the loss is steep and prefer paths along which the loss surface is flatter.

## The smallest model that shows it

The source shows it on a two-parameter model fitted by least squares to a single training point ([[Single training point in the two-parameter model]]): the model predicts `abx` from parameters `a` and `b`, and its minima form the hyperbola `ab = y/x`, a curve that the trajectories approach. At a small step size, gradient descent follows the flow of the original loss to the nearest minimum; at a larger step size it follows a longer path, closer to the flow of the modified loss, and lands at a minimum with a smaller parameter norm, in a flatter region of the loss surface. The two losses have the same minima, so what the step size changes is the path and the minimum it selects, not the set of minima.

## Formal statement

The modified loss and the order in which gradient descent follows it:

![[Backward error analysis of gradient descent]]

The penalty is the square of the slope of the loss surface, the graph of the loss over parameter space:

![[The implicit gradient penalty is the squared slope of the loss surface]]

The two losses have the same minima and the same zeros:

![[The modified loss and the original loss share their minima]]

## Evidence and limits

The source supports its predictions empirically. For five-layer ReLU MLPs on MNIST, the implicit gradient penalty relative to the loss is smaller at larger step sizes and larger network sizes, at the time of maximum test accuracy:

![[Gradient descent at larger step sizes reaches smaller relative gradient penalties]]

In the same experiments, larger step sizes and larger networks reach higher test accuracy together with the smaller penalty:

![[Larger step sizes and higher test accuracy go together in the experiments of the source]]

The analysis is for full-batch gradient descent and a sufficiently differentiable loss ([[Sufficiently differentiable loss]]); the extension to stochastic gradient descent the source leaves beyond its scope, and its stochastic experiments are numerical consistency, not a theorem. The modified equation is a formal series in the step size: the approximation holds below a bound the source does not compute, and at large step sizes gradient descent ricochets or diverges. The penalty changes the trajectory and the minimum selected, not the set of minima, and it does not help gradient descent escape a local minimum. The predictions about test accuracy are tested on small networks and datasets; the source does not prove that the implicit regularization improves generalization.

## Relation to other ideas

- The penalty is a property of the *trajectory*, while [[Edge of stability]] and [[Progressive sharpening]] describe what happens to the *sharpness* during training at large step sizes; this comparison is this note's, and the source says nothing about the sharpness hovering at two over the step size. The source connects its work to the break-even point of Jastrzębski et al. in a substantive sentence: at a break-even point its backward analysis suggests that gradient descent with large learning rates moves toward flatter regions, consistent with its work (line 224).
- Flatness is what the penalty selects for: the slope of the loss surface is the norm of the gradient, not the curvature ([[Flatness (definition)]]), and the source reads its bias towards small slopes as a bias towards the flat minima of the flatness hypothesis.
- The same penalty can be added explicitly, with a free rate instead of the implicit one; the source calls this explicit gradient regularization and uses it as a control study: adding the penalty by hand improves test accuracy on the two-parameter model (Figure A.2) and by more than 12% on a ResNet-18 for CIFAR-10 (Figure 3c), which the source reads as evidence that the `R_IG` term can improve test accuracy independently of how it is controlled.
- Like the other implicit biases, it selects among the minimizers of an overparameterized objective without the objective saying which to prefer ([[Implicit bias of gradient descent]]). The source writes that IGR "does not originate in any specific model architecture or initialization", though its formula explains the influence of these model properties through IGR, and frames its work as part of the perennial question of how learning rate, model size and parameter regularization interact. This note reads IGR as a property of the step size rather than of a limit of training or of width; that comparison is this note's, not the paper's.
