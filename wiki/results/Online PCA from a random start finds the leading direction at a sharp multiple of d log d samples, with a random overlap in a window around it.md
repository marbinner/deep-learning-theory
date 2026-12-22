---
type: result
summary: "Oja's algorithm from a random start has no overlap with one strong direction before a sharp multiple of d log d samples and its final overlap after it, and in a window of order d samples around it the overlap is random."
rigor: proved
kind: theorem
provenance: published
source: "[[dey2026phase]]"
locator: "Theorems 3.3 to 3.6 and 5.1"
assumes: ["[[Spiked covariance model (definition)]]", "[[Uniform initialization on the sphere]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[Dimension tending to infinity]]"]
quantity: ["[[Order parameter]]"]
about: ["[[Computational cost of weak recovery]]", "[[Effective dynamics of summary statistics]]", "[[Spiked covariance model]]"]
models: ["[[Spiked covariance model]]"]
review: draft
---

The inputs $x_1,x_2,\dots$ are independent draws from $\mathcal{N}(0,\,I_d+\beta\, v^\star (v^\star)^\top)$, where $v^\star$ is a unit vector and $\beta>0$. Oja's algorithm starts with the weight vector $w_0$ at a uniform draw from the unit sphere and takes one step for each input:

$$w_k=\frac{w_{k-1}+\eta\,(x_k^\top w_{k-1})\,x_k}{\lVert w_{k-1}+\eta\,(x_k^\top w_{k-1})\,x_k\rVert},\qquad\eta=\frac{c_\eta}d .$$

This is SGD on the loss $-\frac12(x^\top w)^2$ with a projection onto the sphere. Let $c_\eta<2\beta$ and

$$\alpha=c_\eta\Bigl(\beta-\frac{c_\eta}2\Bigr),\qquad s_\star^2=\frac{\beta-c_\eta/2}{\beta\,(1+c_\eta/2)} .$$

As $d\to\infty$, the overlap $\lvert w_n^\top v^\star\rvert$ after $n$ steps behaves as follows.

- If $\frac n{d\log d}$ tends to a number below $\frac1{2\alpha}$, it tends to zero in probability. If it tends to a number above $\frac1{2\alpha}$, the overlap tends to $s_\star$.
- If $n=\bigl\lfloor\frac1{2\alpha}d\log d+u\,d\bigr\rfloor$ with a fixed real $u$, the overlap converges in law to
$$\frac{s_\star\,\mathrm{e}^{\alpha u}\,\lvert Z\rvert}{\sqrt{s_\star^4+\mathrm{e}^{2\alpha u}Z^2}},\qquad Z\sim\mathcal{N}(0,1).$$

Both hold for [[Spherical online SGD|online SGD with the gradient on the sphere]] too, with the same constants, for $n$ of the order $d\log d$. If $c_\eta>2\beta$, the overlap of Oja's algorithm tends to zero for every number of steps that grows without bound.

```quote
Let $n=[\gamma_{*}d\log d+\eta d]$, $\eta\in{\mathbb{R}}$. Then, as $d\to\infty$, $$|\rho_{n}|\stackrel{{\scriptstyle w}}{{\to}}\dfrac{\rho_{*}\exp(\alpha\eta)|G|}{\sqrt{\rho_{*}^{4}+\exp(2\alpha\eta)G^{2}}}$$ where $G\sim{\mathcal{N}}(0,1)$.
[...]
Further, at criticality, when $n=[\gamma_{*}d\log d+\eta d]$ and $d\to\infty,\eta\in{\mathbb{R}}$, the resulting correlation is random and has the same distribution as in ordinary Oja at criticality
```

> [!notation]
> - $\beta$ — the strength of the direction: its variance above that of the others.
> - $v^\star$ — the unit vector in this direction.
> - $\alpha$ — the rate at which a small overlap grows, in units of $d$ steps.
> - $s_\star$ — the overlap at the end.
> - $u$ — the number of steps after the critical one, in units of $d$.
> - $Z$ — a standard Gaussian variable.

## Proof

In the source, Section 6. The overlap follows a recursion with a linear growth at the rate $\frac\alpha d$, a cubic term that stops it, and noise with bounded moments (Lemma 3.2). As long as the overlap is small, the cubic term does not matter, and the noise of the steps can be replaced by independent variables (Lemma 6.2). By the central limit theorem for these, the start and the noise add up to a Gaussian variable (Lemma 6.3). From a time on that lies a slowly growing multiple of $d$ steps before the critical number, where the overlap is still small, the recursion stays near its differential equation, which is logistic in the squared overlap (Lemmas 6.5 and 6.6).

## Remarks

- **What it says about single runs.** The limit law is that of one S-shaped curve in $u$ that is shifted by the random time $-\frac1\alpha\log\lvert Z\rvert$. The theorem is stated for one $u$ at a time. The source describes the whole window as one random path, and its proof compares the run with one logistic curve at each step of the window. It has no theorem on the path as a whole.
- **Where the randomness comes from.** The variable $Z$ holds the random start and the noise of the steps. So the sign of the overlap at the end is not always that of the start (Section 3.2 of the source).
- **Speed against accuracy.** The number of samples is smallest at $c_\eta=\beta$, where it is $\beta^{-2}d\log d$ (Lemma 3.7). The overlap at the end is larger for a smaller learning rate (Lemma 3.8).
- **Against PCA on the whole sample.** The leading eigenvector of the sample covariance matrix has an overlap already for a number of samples in proportion to $d$: [[Spiked covariance model]].
- The source writes the strength of the direction as the square of `θ`, the step-size constant as `δ`, the number $u$ of steps after the critical one in units of $d$ as `η` and the final overlap as `ρ_*`.
