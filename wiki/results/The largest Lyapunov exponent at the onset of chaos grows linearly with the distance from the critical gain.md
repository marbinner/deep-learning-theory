---
type: result
summary: For a threshold power-law transfer function, the relaxation time at the onset of chaos diverges as the inverse square root of the distance from the critical gain, and the largest Lyapunov exponent grows linearly in that distance.
rigor: heuristic
provenance: published
source: "[[kadmon2015transition]]"
locator: "Section VII.1, Eqs. (62) to (64)"
assumes: ["[[Random recurrent rate network]]", "[[Threshold power-law transfer function]]", "[[Large network limit]]"]
independent-of: ["data", "target", "objective", "algorithm"]
quantity: ["[[Largest Lyapunov exponent]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Let a [[Random recurrent rate network]] have a [[Threshold power-law transfer function]] with exponent $\nu>1/2$, and let

$$
\varepsilon = \frac{g^2}{g_c^2} - 1
$$

be the distance of the squared gain from its critical value. As $\varepsilon\to 0$ from above, the relaxation time $\tau_{\mathrm{eff}}$ of the autocorrelation of the local fields grows as $\varepsilon^{-1/2}$, and the [[Largest Lyapunov exponent]] $\Lambda$ grows as

$$
\Lambda = O(\varepsilon).
$$

The amplitude of the normalized autocorrelation scales as a power of $\varepsilon$ that depends on $\nu$: as $\varepsilon^{2}$ for $\nu\le 3/2$ and as $\varepsilon$ for larger $\nu$ (Section VII.1).

> [!notation]
> - $\varepsilon$ — the distance of the squared gain from its critical value, $\varepsilon=g^2/g_c^2-1$.
> - $c$ — the subscript that marks the critical value, as in $g_c$.
> - $\tau_{\mathrm{eff}}$ — the relaxation time of the autocorrelation of the local fields.

```quote
The constant term $a$ vanishes at the transition and depends on $\epsilon$.
In order for a nontrivial solution to exist, all the terms in (60)
should be of the same order of $\epsilon,$ hence the time scale of
$q(\tau$) should scale as $\tau_{eff}\sim 1/\sqrt{\epsilon}$.
The amplitude of $q(\tau)$ should scale as $\epsilon^{2}$ for
$\nu\leq 3/2$ and as $\epsilon$ for larger $\nu$. Finally, $a$
should scale as $O(\epsilon q)$ (as indeed found by an explicit
evaluation of $a$, see appendix), yielding the following scaling
behavior,

$$q(\tau)=\epsilon^{\frac{1}{\rho-1}}f\left(\frac{\tau}{\sqrt{\epsilon}}\right),$$

(62)

where $f(x)$ is of order $1$. The Hamiltonian in (29)
scales as

$$W(\tau)=\epsilon F\left(\frac{\tau}{\sqrt{\epsilon}}\right),$$

(63)

where $F(x)$ is some other function of order $1$. From (63)
it implies that the largest Lyapunov exponent, Eq (31),
scales as

$$\lambda_{L}=O(\epsilon).$$
```

## Derivation

The source expands the dynamic mean-field equation in powers of the normalized autocorrelation and in the small distance from the critical gain. To leading order the equation has a linear term proportional to that distance and a nonlinear term whose power is $3/2$ for $\nu\le 3/2$ and $2$ for larger $\nu$. Balancing the terms makes the time scale of the autocorrelation of order $\varepsilon^{-1/2}$ and its amplitude a power of $\varepsilon$, and the Hamiltonian of the stability problem then scales as $\varepsilon$ times a function of the time divided by $\sqrt{\varepsilon}$. The ground-state energy of that Hamiltonian is of order $\varepsilon$, and the Lyapunov exponent is a function of that energy that is of order $\varepsilon$. The source reports numerical confirmation for $\nu=1$ and $\nu=2$ (Figures 8 and 9).

## Remarks

- The result is an asymptotic statement as $\varepsilon\to 0$. It does not give the numerical coefficient of $\Lambda$, only its order.
- The source notes that a tanh transfer function with the symmetry $h\to-h$ has an exponent of order $\varepsilon^2$ instead, because the amplitude of the fluctuations vanishes at the transition in that symmetric case (Section VII.1). The linear scaling here is the generic case without that symmetry.
- The source argues that the same critical behavior holds for several populations, with the leading fluctuation along the critical eigenvector of the stability matrix (Section VII.2).
