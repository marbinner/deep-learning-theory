---
type: result
summary: "In a linear teacher-student model with a fixed anisotropic input modulation, epoch-wise double descent arises because fast-learning features produce an initial U-shaped curve and slower features later produce a second descent."
rigor: heuristic
provenance: published
source: "[[pezeshki2022multiscale]]"
locator: "Section 2, Eqs. (9)–(15); Section 3, Figure 3"
assumes: ["[[Inputs are a fixed linear modulation of Gaussian latents]]", "[[The modulation matrix has two singular values]]", "[[A Gaussian linear teacher]]", "[[Noiseless labels]]", "[[Linear regression (definition)]]", "[[Zero initialization]]", "[[Gradient descent (definition)]]", "[[No explicit regularization]]", "[[High-dimensional limit of the modulated teacher-student model]]"]
shows: ["[[Double descent]]"]
about: ["[[Double descent]]"]
models: ["[[Linear regression]]"]
review: draft
---

Take the linear teacher-student model in which observed inputs are a fixed linear modulation of Gaussian latents ([[Inputs are a fixed linear modulation of Gaussian latents]]), the teacher is a Gaussian linear function on the latent inputs ([[A Gaussian linear teacher]]), the labels are noiseless ([[Noiseless labels]]), and a [[Linear regression (definition)|linear student]] initialized at zero ([[Zero initialization]]) is trained by [[Gradient descent (definition)|gradient descent]] on the squared loss without explicit regularization ([[No explicit regularization]]) in the limit of [[High-dimensional limit of the modulated teacher-student model|proportional sample size and dimension]]. If the modulation matrix has two singular values ([[The modulation matrix has two singular values]]), $\sigma_1$ and $\sigma_2$, with condition number $\kappa = \sigma_1/\sigma_2$, the source obtains a closed-form expression for the generalization error as a function of training time $t$. Equation (11) of the source puts $\sigma_1^2$ and $\sigma_2^2$ in the time scales, while the source's prose states that the learning speed of each feature is scaled by the magnitude of its singular value (Section 2.2) and that $\kappa = 100$ gives a subset of features learned $100$ times faster than the rest (Figure 2 discussion). The fast features produce the initial U-shaped curve and overfitting, and the slower features subsequently fit and produce the second descent. When $\kappa$ is so large that the slow features are effectively never learned, the curve shows only conventional overfitting. The source verifies the prediction by simulations of the model and reports a qualitatively similar curve for a ResNet-18 on CIFAR-10 with label noise.

```quote
The phase diagram along with the corresponding generalization curves in Figure 2 illustrate that features that are learned on a faster time-scale are responsible for the initial conventional U-shaped generalization curve, while the second descent can be attributed to the features that are learned at a slower time-scale.
```

> [!notation]
> - $z$ — the latent input vector.
> - $F$ — the fixed modulation matrix.
> - $w^\star$ — the teacher's weight vector.
> - $\hat w$ — the linear student's weight vector.
> - $a$ — the alignment between teacher and modulated student weights, $\frac{1}{d} (w^\star)^\top F \hat w$; the source writes it `R`.
> - $q$ — the squared modulated norm of the student, $\frac{1}{d}\hat w^\top F^\top F \hat w$; the source writes it `Q`.
> - $d_1$ — the number of singular values of $F$ equal to $\sigma_1$.
> - $\sigma_1$, $\sigma_2$ — the two singular values of the modulation matrix.
> - $\kappa$ — the condition number $\sigma_1/\sigma_2$.

## Derivation

For a general modulation matrix $F$ the source solves the gradient-descent dynamics exactly in terms of the eigenvalues of the sample second moment of the modulated inputs: the alignment and norm are traces of powers of $I - \eta$ times that matrix (Eqs. 9–10 of the source). For the two-singular-value modulation it applies the replica method to obtain approximate scalar equations (Eqs. 11–15) and evaluates the teacher-student error $\frac{1}{2}(1 + q - 2a)$ as a function of training time and ridge penalty; the source calls these approximate solutions (Section 2.2), and this note records the method as heuristic. In the same calculation, the ridge penalty $\lambda$ and the inverse training time $1/(\eta t)$ enter the effective objective together, which the source uses to explain why intermediate regularization acts like early stopping (Section 3.1).

## Remarks

- The analyzed model is linear and the anisotropic input covariance is fixed by $F$; no hidden layer or width is varied, so this is an explanation of epoch-wise double descent in training time, not of model-wise double descent or the location of its peak in width.
- The source's macroscopic quantities $a$ and $q$ are computable along a trajectory, but the paper does not test whether an early-time value predicts any feature of a later curve as a function of width.
- The ResNet-18 experiment on noisy CIFAR-10 is a qualitative comparison and is not part of the analytical result.
