---
type: concept
summary: Among the many parameter values that fit the data, gradient descent selects particular ones without an explicit penalty, such as the minimum-norm or maximum-margin solution, or the conjectured minimum nuclear norm solution.
home: "[[Generalization]]"
prerequisites: ["[[Gradient descent]]", "[[Linear regression]]"]
status: partial
review: draft
---

> [!claim]
> When a training objective has many minimizers, gradient descent does not choose among them arbitrarily: from a given initialization its path ends at a solution with a definite norm or margin, although no such quantity appears in the objective.

A model with more parameters than training examples usually has many parameter values that fit the data exactly. The training loss is the same at all of them, so it cannot say which one is better. The algorithm can. **Implicit bias** is the preference that an optimization algorithm has for some of these minimizers over others, a preference that comes from the path it takes and not from a penalty added to the objective. Soudry et al. introduce the question in these terms [[soudry2018implicit]].

The solutions that fit the data can differ sharply in how they predict on new data, so the question of which one the algorithm reaches is part of the explanation of why overparameterized models generalize; Gunasekar et al. make this point for matrix factorization [[gunasekar2017implicit]]. This page treats gradient descent. It covers the smallest setting, linear least squares, where the selected solution has minimum Euclidean norm; separable classification, where the norm diverges and the direction converges to the maximum-margin classifier; homogeneous networks, where every limit point of the normalized parameters is along a Karush–Kuhn–Tucker point of a maximum-margin problem; and matrix factorization, where the conjecture is that the selected matrix has minimum nuclear norm.

```widget
id: gradient-descent-maximum-margin
caption: Ten points in the plane that a line through the origin separates, with the separator of the [[maximum-margin classifier]] and its margin in grey, and the separator that gradient descent on the logistic loss has reached after a chosen number of steps. [[Gradient descent on separable data converges to the maximum-margin direction]] says that the two directions agree in the limit. The approach is slow, because the weight vector grows only like the logarithm of the number of steps, which is why each choice of the control is ten times as many steps as the one before it. The line of gradient descent is a simulation; the maximum-margin separator is computed exactly.
```

## Intuition

![[Implicit bias]]

The objective of an underdetermined problem is flat along some directions in parameter space: moving along them does not change the training loss. Gradient descent moves only along the directions spanned by the gradients it sees. The component of the initialization in the remaining directions is never changed, and the components that the gradients do reach are the ones the algorithm selects. Starting at zero removes the first kind of component, so the limit is determined by the span of the gradients alone. Soudry et al. state the general question in their introduction [[soudry2018implicit]].

For least squares, the gradients span the row space of the data matrix. Among all exact solutions, exactly one lies in that row space, and it is the one of smallest Euclidean norm. For a separable classification problem the loss has no finite minimizer, so the norm grows without bound; the direction is still selected, now by the examples that keep the largest gradient as the loss falls. Soudry et al. show that the exponential tail of the loss makes those examples the support vectors of the maximum-margin problem [[soudry2018implicit]]. For a factorized matrix the gradient flow moves on a curved manifold, and Gunasekar et al. show that the selection depends on the initialization in a more delicate way [[gunasekar2017implicit]]. For a homogeneous network, Lyu and Li study the normalized margin, the smallest training margin divided by the norm of the parameters to the power of the homogeneity order [[lyu2020gradient]].

## The smallest model that shows it

The smallest setting is linear least squares with more parameters than samples. The data matrix $X$ has $n$ rows and $p$ columns with $p>n$, so the equation $X\theta=y$ has infinitely many solutions. Gradient descent on $\lVert y-X\theta\rVert^2$ from $\theta_0=0$ with a learning rate $0<\eta\le 1/\lambda_{\max}(X^\top X)$ reaches one of them [[hastie2022surprises]].

![[Gradient descent from zero converges to the minimum-norm least squares solution]]

The proof is a one-line observation about the updates. Each update adds a multiple of $X^\top(y-X\theta_t)$, which lies in the row space of $X$, so every iterate lies in the row space of $X$. If the iterates converge to a least squares solution, the limit lies in the row space too. The minimum-norm least squares solution is the only least squares solution in the row space, so the limit is that solution. The source states the argument for this proposition [[hastie2022surprises]].

The zero initialization is part of the statement. A nonzero component of $\theta_0$ in the null space of $X$ is unchanged by every update, so the limit would be the minimum-norm solution plus that component; the source proves the zero-initialization case from the update formula [[hastie2022surprises]]. The classification problem below has no finite minimizer, but the same question remains: which direction does the algorithm select?

## Formal statement

The formal statements make the selection precise in three settings. They differ in what is selected, a norm or a margin, and in the assumptions needed to prove that the limit has it.

### Separable classification

When the data is linearly separable, the logistic and exponential losses have no finite minimizer: to drive the loss to zero the norm of the weight vector must diverge. The direction of the weight vector can still converge. Soudry et al. prove that it converges to the maximum-margin classifier, the solution of the hard-margin support vector machine [[soudry2018implicit]].

![[Gradient descent on separable data converges to the maximum-margin direction]]

The theorem needs the loss to have an exponential tail. The gradient is then dominated by the examples with the smallest margin, which are the support vectors, and the limit direction satisfies the Karush–Kuhn–Tucker conditions of the hard-margin problem. The convergence is slow: the training loss falls as $O(1/t)$, while the direction approaches the limit only as $O(1/\log t)$ for almost every dataset. Soudry et al. use this to explain why continuing to train after the training error reaches zero can still change the classifier [[soudry2018implicit]].

### Homogeneous networks

For a network, the parameter vector is not the predictor itself, and the norm of the parameters can grow while the function changes only in scale. Lyu and Li study networks that are homogeneous in their parameters, so that scaling all parameters by $s$ scales the output by $s^L$ [[lyu2020gradient]]. The quantity that replaces the norm of the weight vector is the normalized margin, the smallest training margin divided by $\lVert\theta\rVert^L$.

![[Gradient descent on homogeneous networks converges to a KKT point of the maximum-margin problem]]

The result is a statement about limit points: every limit point of the normalized parameters is along a Karush–Kuhn–Tucker point of the maximum-margin problem. It does not say that the limit is the global maximum-margin solution, and Lyu and Li explain that without further assumptions on the network this stronger conclusion can fail [[lyu2020gradient]]. This theorem is for gradient descent, and it needs a network with a smooth output. For gradient flow the source proves the same under the weaker regularity condition (A1), which ReLU networks meet, and for the exponential loss; the logistic and cross-entropy cases are extensions in its Appendices A and G.

![[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]]

### Factorized matrices

A matrix factorization is a two-layer network with linear activations [[soudry2018implicit]]. Gunasekar et al. study the underdetermined problem of fitting linear measurements of a positive semidefinite matrix $Z=UU^\top$ by gradient flow on the factor $U$ [[gunasekar2017implicit]]. They conjecture that, for any full-rank initial matrix, if the limit as the initialization goes to zero exists and is a global optimum that fits the measurements, it is a matrix of minimum nuclear norm.

![[Factorized gradient flow converges to the minimum nuclear norm solution]]

They prove a version of the conjecture for commuting measurement matrices, with the initial matrix $\alpha I$ [[gunasekar2017implicit]].

![[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]]

Both statements are about gradient flow with the initialization sent to zero. Gunasekar et al. report experiments in which gradient descent with a small step size and an initialization close to zero finds solutions whose nuclear norm is close to the minimum, and they observe that a finite step size or a finite initialization can select other solutions [[gunasekar2017implicit]].

## Evidence and limits

The selected solution need not be the best for prediction. Soudry et al. show that for the logistic loss the population loss and a validation loss can increase logarithmically even while the margin improves; they argue that the max-margin direction can still improve the classification error [[soudry2018implicit]]. Gunasekar et al. say that whether a minimum nuclear norm solution is good for reconstruction or learning is a separate question [[gunasekar2017implicit]]. Lyu and Li prove convergence to a Karush–Kuhn–Tucker point, not to a global maximum-margin solution [[lyu2020gradient]].

The theory also does not cover every network used in practice. The homogeneous network results require homogeneity, so networks with bias terms are outside the theorem; Lyu and Li nevertheless report that the normalized margin increases in their experiments with a CNN that has biases [[lyu2020gradient]].

The evidence includes experiments as well as theorems. Soudry et al. train a convolutional network on CIFAR-10 with stochastic gradient descent and report that, approximately, the training loss decays as $t^{-1}$, the norm of the last weight layer grows logarithmically, the validation loss increases, and the validation error slowly improves [[soudry2018implicit]]. Lyu and Li train CNNs on MNIST and CIFAR-10 and report that the normalized margin keeps increasing during training [[lyu2020gradient]]. These observations are for those networks and datasets; they are not a proof that the theorems extend to them.

The least-squares result needs the zero initialization; the classification result holds for any starting point and any small enough step size [[soudry2018implicit]]. The matrix factorization statements take a limit of the initialization, not a fixed one [[gunasekar2017implicit]].

## Relation to other ideas

The least-squares case is treated in more detail in [[Minimum-norm interpolation]] and is the linear case of [[Linear regression]]. The classification case is [[Max-margin bias on separable data]], the matrix case is [[Implicit bias in matrix factorization]], and the network case is [[Implicit bias of homogeneous networks]]. This page is the overview that connects them.

The bias depends on the algorithm. Soudry et al. show that ADAM on a simple separable data set does not converge to the maximum-margin direction, while adding momentum does not qualitatively change the bias in their experiment [[soudry2018implicit]]. The general question of how optimizers differ is [[Optimizer-dependent implicit bias]]; for stochastic gradient descent see [[Implicit regularization of SGD]].

The selected solutions are also related to interpolation and double descent. The least-squares result identifies the interpolant that gradient descent reaches, and the risk of that interpolant is the subject of [[Double descent]] and [[Interpolation]]. Whether the selected solution generalizes is a separate question; Gunasekar et al. say that whether a minimum nuclear norm solution is good for reconstruction or learning is separate from the bias that selects it [[gunasekar2017implicit]].

The matrix factorization problem is itself a two-layer network with linear activations. It shows that the parameterization, not only the objective, can determine the selected solution; the source says the bias is more delicate than in the convex case because finite step sizes and finite initialization can change it [[gunasekar2017implicit]].

What gradient descent selects beyond homogeneous networks is the open problem [[Implicit bias beyond homogeneous models]].
