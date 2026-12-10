---
type: result
summary: A single-neuron target is learned by gradient descent on a one-neuron network with a sample size of order d log d, while any rotationally invariant kernel method is bounded away from it below a power of the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[ghorbani2021linearized]]"
locator: "Section 3.3, Theorems 3 and 4"
assumes: ["[[Inputs uniform on the sphere]]", "[[Noiseless labels]]", "[[Squared loss]]", "[[Gradient descent (definition)]]"]
independent-of: [architecture, initialization, regime]
uses: ["[[Rotational invariance (definition)]]"]
about: ["[[Limitations of the kernel regime]]"]
models: ["[[Two-layer network]]", "[[Random features model]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$, let the labels be the values of the target with no noise ([[noiseless labels]]), and let the target be the output of one neuron,

$$f^\star(x) = \varphi(w^{\star\top} x), \qquad \lVert w^\star \rVert = 1,$$

for a fixed direction $w^\star$ and an activation $\varphi$. Let $k$ be an integer and $\delta > 0$, and take $d$ large.

- **A trained network.** With a number of training examples $n \ge C\, d \log d$ for a constant $C$ that depends on $\varphi$ and on technical conditions the source states for it, [[Gradient descent (definition)|gradient descent]] on the weights $w$ of a one-neuron network, minimizing the empirical [[squared loss]], reaches a test error of order $(d \log d)/n$.
- **Any kernel method.** For every $n$ with $d^{k+\delta} \le n \le d^{k+1-\delta}$, the error of any method of the form (16) of the source whose kernel is [[Rotational invariance (definition)|rotationally invariant]] stays bounded away from zero: it is the squared norm of the part of $\varphi$ above degree $k$, up to a term that vanishes in probability,

$$R_K(\varphi, X) = \lVert \varphi_{> k} \rVert_{L_2}^2 + o_{d,\mathbb{P}}(1),$$

and [[Kernel ridge regression|kernel ridge regression]] reaches it.

The two statements together separate the network trained by gradient descent from every kernel method on one target: the network's error goes to zero as $n$ grows, and the kernel's does not.

```quote
Repeating the same argument of Section 2.3, we
see that Theorems 3 and
4 imply a separation between kernel methods, with rotationally invariant kernels,
and gradient-descent trained neural networks.
[...]
Namely, if $n\geq C\,d\log d$ samples are used (and under some technical conditions on $\sigma$), gradient descent
reaches prediction error of order $(d\log d)/n$
[...]
In contrast, Theorems 3 and 4 imply that, for any integer $\ell$,
and any $d^{\ell+\delta}\leq n\leq d^{\ell+1-\delta}$, any kernel method has test error bounded away from zero. Namely
[...]
This test error is achieved by kernel ridge regression.
```

> [!notation]
> - $C$ — a constant, depending on $\varphi$.
> - $\delta$ — a positive constant, however small: the power of $d$ by which the sample size falls short of $d^{k+1}$.

## Proof

In the source, Section 3.3: the bound on the trained network is the result of Mei, Bai and Montanari (2016) that the source reports there, on gradient descent on a single-neuron network; the bound on every kernel method is Theorem 3 of this paper, and the fact that kernel ridge regression attains it is Theorem 4.

## Remarks

- The source writes `f_\star(x)=\sigma(\langle w_\star, x\rangle)` with `\|w_\star\|_2=1` and `\ell` for the degree; this page writes $\varphi$ for the activation and $k$ for the degree. The error of the kernel is measured against the Hermite expansion of the activation, which is what the one-dimensional projection $\varphi_{>k}$ is: the part of $\varphi$ orthogonal to the polynomials of degree at most $k$ under the standard Gaussian measure.
- The estimator that attains the kernel's error is kernel ridge regression, whose reproducing kernel Hilbert space norm the method minimizes besides the training loss; the wiki has no note for it yet, and the source states its solution in Section 3.2.
- The statement is about a target that a two-layer network represents exactly with one unit, and about the sample size at which the kernel stops having a non-vanishing error. It says nothing about optimization on the network side beyond the existence of gradient descent with enough samples, and nothing about what a network of finite width does at a smaller sample size.
- The upper and lower bounds are for different sample sizes in the source: the network's bound needs $n \ge C d \log d$ and the kernel's is stated for every power $d^{k+\delta} \le n \le d^{k+1-\delta}$, so the comparison is at sample sizes above $d \log d$, where the kernel's error is still that of degree $k$ regression for every $k$ with $d^{k+1-\delta} \le n$.
- The two error statements do not name the same object: the network's bound is on the test error of the trained one-neuron network, and the kernel's is on $R_K$, the best error available to the span of the kernel at the training inputs. The separation is that the first goes to zero with $n$ and the second does not.
