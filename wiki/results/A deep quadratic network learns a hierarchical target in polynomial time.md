---
type: result
kind: theorem
rigor: proved
provenance: published
summary: A quadratic DenseNet trained by a variant of SGD learns a hierarchical target of depth growing with the dimension, to any accuracy, from polynomially many samples.
source: "[[allen2020backward]]"
locator: "Theorem 1"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Hierarchical target network]]", "[[Quadratic DenseNet]]", "[[Zero initialization of the trainable matrices]]", "[[Squared loss]]", "[[Distillation regularizer between the two copies of each layer]]", "[[Layerwise-pretrained SGD]]", "[[Depth grows slower than log log of the dimension]]"]
about: ["[[Role of depth in feature learning]]", "[[Hierarchical learning and backward feature correction]]", "[[Feature learning in deep non-linear networks]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the inputs be [[isotropic Gaussian covariates|isotropic Gaussian]] in $\mathbb{R}^d$ — the source states the theorem for any input distribution that is isotropic and hyper-contractive, of which the standard Gaussian is one instance and a mixture of non-spherical Gaussians another (Proposition 5.1) — and let $G^\star$ be a [[hierarchical target network]] of depth $L = o(\log\log d)$ whose widths satisfy $m_\ell \le d^{1/C^{\ell+C_1}}$, whose normalized sums satisfy $\mathbb{E}[\mathbf{Sum}(G^\star_\ell(x))] \le 2^{C_1^\ell} m_\ell$, whose coefficients have the information gap $\alpha_{\ell+1}/\alpha_\ell \le d^{-1/C^\ell}$, whose weight matrices have singular values between $1/\kappa$ and $\kappa$ with $\kappa \le 2^{C_1^L}$, and whose connection graph satisfies $\{2, 3, \dots, \ell-C_1\} \cap \mathcal{J}_\ell = \varnothing$ for all $\ell$, for absolute constants $C > C_1 \ge 2$. Let a [[quadratic DenseNet]] of the same depth be trained on $n$ samples with $n$ a polynomial in $d/\varepsilon$ by [[layerwise-pretrained SGD]] — Algorithm 1 of the source, which starts the trainable matrices at zero and warm-starts each second copy from the singular value decomposition of the first — with over-parameterization $m$ also polynomial in $d/\varepsilon$ and learning rate $\eta$ equal to the inverse of a polynomial in $d/\varepsilon$, on the [[squared loss]] plus the [[distillation regularizer between the two copies of each layer]], from the [[zero initialization of the trainable matrices]].

Then for every $\varepsilon \in (0, 1)$, with probability at least $0.99$, training finds a learner network $F$ in time polynomial in $d/\varepsilon$ whose population squared error is at most $\varepsilon^2$:

$$\mathbb{E}_{x \sim \mathcal{D}}\bigl(G^\star(x) - F(x)\bigr)^2 \le \varepsilon^2 .$$

```quote
In the parameter regime defined above, for every sufficiently large $d>0$, every $L=o\left(\log\log d\right)$, every $\varepsilon\in(0,1)$, consider any target network $G^{\star}(x)$ satisfying the above parameters. Then, given $N={\mathsf{poly}}(d/\varepsilon)$ i.i.d. samples $x$ from $\mathcal{D}$ with corresponding labels $G^{\star}(x)$, by applying Algorithm 1 (a variant of SGD) with over-parameterization $m={\mathsf{poly}}(d/\varepsilon)$ and learning rate $\eta=\frac{1}{{\mathsf{poly}}(d/\varepsilon)}$ over the training objective (2.3), with probability at least 0.99, we can find a learner network $F$ in time ${\mathsf{poly}}(d/\varepsilon)$ such that:

$\displaystyle\operatornamewithlimits{\mathbb{E}}_{x\sim\mathcal{D}}\big(G^{\star}(x)-{F}(x)\big)^{2}\leq\varepsilon^{2}\hskip 10.00002pt\text{and }\hskip 10.00002pt\operatornamewithlimits{\mathbb{E}}_{x\sim\mathcal{D}}\big(G^{\star}(x)-\widetilde{F}(x)\big)^{2}\leq\varepsilon^{2}\kern 5.0pt.$
```

> [!notation]
> - $C$, $C_1$ — the absolute integer constants of the theorem, with $C > C_1 \ge 2$.
> - $\varepsilon$ — the target error of the training run.
> - $F$ — the learner network found by training, in the re-parameterized form of the source.

## Proof

In the source, Theorem 1 is a special case of Theorem 1' of Appendix A, whose proof occupies Appendices C to F. The argument proceeds by induction on the layer: it shows that the hidden features of the learner approach those of the target up to a unitary transformation, using backward feature correction (Theorem 2) so that the error of the lower layers is reduced once the higher layers are trained.

## Remarks

- The result is about a quadratic DenseNet trained by the variant of SGD of the source, not about a ReLU network trained by vanilla SGD; the source says the quadratic activation is a theoretical convenience and reports that quadratic networks perform like ReLU ones in its experiments.
- The source's experiments check the mechanism on ResNet-34 and WideResNet-34 on CIFAR, but the theorem is stated for the teacher-student setting with a target from the same class, and not for image data.
- The depth $L$ enters the exponent of the target's degree, $2^L$, so a deeper target is a harder function for any method that does not learn hierarchically; the next statement makes the comparison with kernel methods.
