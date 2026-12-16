---
type: concept
summary: "Target functions that networks learn efficiently but that any kernel method needs far more samples for."
home: "[[Feature learning]]"
prerequisites: ["[[Neural tangent kernel]]"]
frameworks: ["[[Neural tangent kernel]]"]
models: ["[[Random features model]]", "[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A target that is the output of a single neuron is learned by gradient descent on a one-neuron network from a sample size of order $d \log d$, while every rotationally invariant kernel method is bounded away from it at every sample size below a power of the dimension; and on a sparse linear target the two ends of the initialization scale select different interpolants, one generalizing with few samples and the other not.

**Limitations of the kernel regime** is the body of results that say what a network gains by moving its features, over what it gains by staying put. The kernel regime is the limit in which the parameters barely move and training follows a fixed kernel: [[chizat2019lazy]] prove that a model whose output starts at zero stays in its linearization as the output scale grows, and [[jacot2018neural]] show that the wide limit of a network trained by gradient descent is exactly this limit. What is lost on the way is measured in sample complexity. [[ghorbani2021linearized]] exhibit a target that a one-neuron network learns with $n \ge C\, d \log d$ samples and that every rotationally invariant kernel method fails to learn at every sample size below a power of $d$; [[woodworth2020kernel]] show that the scale of the initialization moves the implicit bias between the smallest $\ell_2$-norm and the smallest $\ell_1$-norm interpolant, and that on a sparse target the two differ in the number of samples they need. The page gathers what is proved, what is measured, and what is still conjectured.

## Intuition

A kernel method is linear in its features, so what it can learn is fixed before training starts. On the sphere, a rotationally invariant kernel breaks the space of functions into the harmonics of each degree, and acts on each by one number that depends on the degree alone. With $n$ samples the method sees the data through the kernel evaluated at those $n$ points, and Theorem 3 of the source says how far it can reach: for $n \le d^{k+1-\delta}$ with $\delta > 0$, the error $R_K$ of the best fit in the span of the kernel at the training inputs is the error of the best fit to the degree-$k$ part of the target plus the squared norm of the part of the target above degree $k$, up to a term of order $\varepsilon$ times the product of the target's $L_2$ norm and the norm of its part above degree $k$ — the fit resolves the target only up to degree $k$, and the rest of the target stays in the error. The projection is not small for a single neuron: $\varphi(w^\top x)$ has an expansion in every degree, so the error stays bounded away from zero until the sample size grows as a power of $d$ that any fixed $k$ eventually allows.

The network side of the same separation is an optimization fact: the target is the output of one neuron, so gradient descent on the weights of a one-neuron network has the target in its own family, and with $n \ge C\,d\log d$ samples it reaches an error of order $(d\log d)/n$, which goes to zero as $n$ grows, while the error of any rotationally invariant kernel method stays bounded away from zero below a power of $d$.

The second limitation is about which interpolant is reached, not about which functions are reachable. A linear model with more parameters than samples has many exact fits, and training selects one. [[woodworth2020kernel]] compute the selection for the diagonal linear network: at a large initialization scale it is the smallest $\ell_2$-norm fit, and at a small one the smallest $\ell_1$-norm fit. On a target with $r^\star$ nonzero coefficients, the $\ell_1$ interpolant of the rich limit generalizes with $n = \Omega(r^\star \log d)$ samples and the $\ell_2$ interpolant of the kernel regime needs $n = \Omega(d)$, so the two ends of the initialization scale select interpolants with different sample complexity.

## The smallest model that shows it

The smallest setting in which the separation is proved is the one of [[ghorbani2021linearized]]: inputs uniform on the sphere of radius $\sqrt{d}$, noiseless labels, and a target that is the output of one neuron, $f^\star(x) = \varphi(w^{\star\top} x)$. The kernel side is the error $R_K$ of the best fit in the span of a rotationally invariant kernel at the training inputs; Theorem 3 of the source bounds it from below by the squared norm of the part of $\varphi$ above degree $k$ for every $n \le d^{k+1-\delta}$, and Theorem 4 shows that kernel ridge regression attains that bound. The network side is the result that the source reports from Mei, Bai and Montanari (2016): gradient descent on a one-neuron network reaches an error of order $(d\log d)/n$ once $n \ge C\, d \log d$. Both are in the statement below, which is Section 3.3 of the source.

![[A single-neuron target that a linearized network cannot learn without many samples]]

The consequence for the neural tangent kernel is direct, because the kernel of a fully connected network with Gaussian initialization is rotationally invariant: the target is learned by a network trained by gradient descent and not by the kernel that describes the same network in the wide limit.

A target with a component above degree $k$ gives the same conclusion without any network; the general statement, for any target and any rotationally invariant kernel, is already on this wiki:

![[Kernel methods need polynomially many samples in the degree of the target]]

The second model is the diagonal linear network: a linear predictor whose coefficients are differences of squared weights, $f(w, x) = \sum_j (w_{+,j}^2 - w_{-,j}^2)\, x_j$, trained by gradient flow from an initialization at scale $\alpha$. It is linear in $x$, so every exact fit is equally good on the training data, and the whole question is which one training reaches. [[woodworth2020kernel]] compute it for every $\alpha$: the fit is the minimizer of an explicit penalty $Q_\alpha$ over the exact fits, which is proportional to the squared $\ell_2$ norm as $\alpha \to \infty$ and to the $\ell_1$ norm as $\alpha \to 0$.

![[Gradient descent on a two-layer linear model interpolates with the smallest L2 norm at a large scale and with the smallest L1 norm at a small one]]

On a sparse target with $r^\star$ nonzero coefficients, the two limits part company at $n = \Omega(r^\star \log d)$ versus $n = \Omega(d)$ samples. The same paper shows that two other knobs move the transition: the order of homogeneity, or depth, of a $D$-homogeneous model hastens the transition into the rich limit (Section 5), and in a matrix factorization of width $k$ the width controls the transition in a way distinct from the scale, the relevant quantity being the scale of the lifted model $\sigma\sqrt{k}$, with the rich limit requiring an even smaller initialization for large $k$ (Section 6).

## Formal statement

The separation is a pair of theorems and the comparison the source draws between them. The kernel side holds under [[inputs uniform on the sphere]] and [[noiseless labels]]; the network side adds the conditions the source's reported result carries. The statement embeds below; the setting of each part, what it does not depend on, and the translation of the source's notation are in the note.

![[A single-neuron target that a linearized network cannot learn without many samples]]

Two more statements place the separation. The first says when the lazy regime is reached at all, for any model whose output starts at zero, not only for wide networks:

![[A model whose output vanishes at initialization stays in its linearization as the output scale grows]]

The second is the source's conjecture for the case neither theorem covers, a finite number of neurons and a finite number of samples, where the authors expect the smaller of the two sizes to set the degree:

![[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]]

Later work computes the test error of the same model in the polynomial scaling of [[hu2024asymptotics]]. When the sample size and the width scale as distinct powers of the input dimension and the smaller exponent is not an integer, the fit reaches the degree set by the smaller size for typical targets with noiseless labels:

![[Random features ridge regression matches polynomial regression when the sample size and the width scale at different powers of the dimension]]

When the two scale as the same non-integer power of the input dimension, the test error instead depends on the penalty, the ratio of the two sizes and the activation, and has a peak at the interpolation threshold:

![[At equal power scaling the test error of random features ridge regression peaks at interpolation and differs from the projection]]

## Evidence and limits

- **What is proved.** The separation of the first section is a theorem pair about the sphere: a lower bound for every rotationally invariant kernel method and an upper bound attained by kernel ridge regression, against a reported result on gradient descent for the network side. The diagonal-model result is proved exactly, with the penalty $Q_\alpha$ in closed form. The sample-complexity comparison on the sparse target is stated in the source with a reference to its Figure 1(c), and the $\ell_1$ side is reported from Corollary 2 of Gunasekar, Woodworth, Bhojanapalli, Neyshabur and Srebro as the source reports it.
- **What the conditions cost.** The lower bound needs rotationally invariant kernels, so it does not cover a convolutional kernel, and inputs uniform on the sphere. The network-side bound needs $n \ge C\,d\log d$ and technical conditions on the activation that the source states for the reported result; it says nothing about a network of finite width at a smaller sample size. The diagonal result is about gradient flow to an exact fit, and the source notes that the parameters at zero are a saddle point, so an exponentially small $\alpha$ makes escape from near zero slow: the regime that generalizes best is the one that is hardest to reach.
- **What is measured.** The lazy regime is not only a limit: [[chizat2019lazy]] measure the accuracy of large-scale convolutional networks on CIFAR-10, and [[arora2019exact]] measure the gap between the exact convolutional kernel and the finite network.

![[Lazy training degrades the accuracy of convolutional networks]]

![[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]]

Both are empirical: two architectures on one dataset for the first, and two architectures (vanilla CNN and CNN with global average pooling) on one dataset for the second. They are evidence that the kernel regime is a weak description of a practically trained network, not a theorem.

- **What is conjectured.** The degree that a random features model reaches at a finite $n$ and a finite $m$ is conjectured in the statement above, which its source leaves to future work. [[hu2024asymptotics]] proves it for typical random high-degree targets when the two sizes have distinct exponents and the smaller is not an integer; when both exponents are non-integer, pointwise convergence for every fixed target sequence is already proved in [[mei2022hypercontractivity]], and the pointwise statement otherwise (including the equal-exponent case) is still open.
- **What the separation does not say.** It is a statement about approximation and sample size in a limit, not about optimization at finite width, and it does not say that every trained network beats every kernel method at every sample size: the network-side bound needs $n \ge C\, d \log d$, and the kernel-side bound is the best error available to the span of the kernel, which kernel ridge regression attains. What it proves is that no rotationally invariant kernel method closes the gap below a power of $d$, while a network trained by gradient descent does.

## Relation to other ideas

- **[[Neural tangent kernel]]** is the regime this page measures: the framework page states what the kernel describes, and this page states what it cannot do.
- **[[Spectral bias]]** is the phenomenon the separation quantifies. A kernel method fits the low harmonics of a target first and the high ones last, and this page says how high it can reach at a given sample size.
- **[[Lazy and rich regimes]]** is the spectrum this page sits at one end of: the scale of the initialization moves a model between the two, and the two ends select different interpolants.
- **[[Minimum-norm interpolation]]** is the kernel end of that spectrum: the $\ell_2$ interpolant of the diagonal model is the minimum-norm least squares solution of the [[Linear regression]] trained on the raw inputs.
- **[[Implicit bias of gradient descent]]** is the general phenomenon: training selects one solution among many, and the diagonal model is the setting in which the selection is computed exactly and shown to depend on the initialization scale.
- **[[Kernel ridge regression]]** is the estimator that attains the kernel's lower bound, and the wiki has no page for it yet; the source states its solution in its Section 3.2.
