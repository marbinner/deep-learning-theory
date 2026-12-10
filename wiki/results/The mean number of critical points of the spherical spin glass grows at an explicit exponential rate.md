---
type: result
summary: For the spherical spin glass, the mean number of critical points below a level, and of those of a fixed index, grows exponentially in the dimension at a rate given in closed form.
rigor: proved
kind: theorem
provenance: published
source: "[[auffinger2013random]]"
locator: "Theorem 2.5, Theorem 2.8, and Eqs. (2.13)–(2.16)"
assumes: ["[[Spherical spin-glass Hamiltonian]]", "[[The number of spins grows without bound]]"]
independent-of: [data, target, architecture, initialization, algorithm]
quantity: ["[[Complexity of a random landscape]]"]
review: draft
---

Let $\mathcal{L}_{\Lambda,D}$ be the [[Spherical spin-glass Hamiltonian]] of order $D$ in $\Lambda$ spins, and let [[The number of spins grows without bound|the number of spins grow without bound]]. For every $D\ge 2$, every integer $k\ge 0$ and every level $u$,

$$\lim_{\Lambda\to\infty}\frac{1}{\Lambda}\log\mathbb{E}\bigl[\mathrm{Crit}_{\Lambda}(u)\bigr]=\mathcal{G}_{D}(u), \qquad \lim_{\Lambda\to\infty}\frac{1}{\Lambda}\log\mathbb{E}\bigl[\mathrm{Crit}_{\Lambda,k}(u)\bigr]=\mathcal{G}_{k,D}(u),$$

where the [[Complexity of a random landscape|complexities]] are those of the counts of critical points of value at most $\Lambda u$, and

$$\mathcal{G}_{D}(u)=\begin{cases}\tfrac{1}{2}\log(D-1)-\tfrac{D-2}{4(D-1)}u^{2}-\mathcal{I}(u), & u\le -E_{\infty},\\[2pt] \tfrac{1}{2}\log(D-1)-\tfrac{D-2}{4(D-1)}u^{2}, & -E_{\infty}\le u\le 0,\\[2pt] \tfrac{1}{2}\log(D-1), & 0\le u,\end{cases}$$

$$\mathcal{G}_{k,D}(u)=\begin{cases}\tfrac{1}{2}\log(D-1)-\tfrac{D-2}{4(D-1)}u^{2}-(k+1)\mathcal{I}(u), & u\le -E_{\infty},\\[2pt] \tfrac{1}{2}\log(D-1)-\tfrac{D-2}{D}, & -E_{\infty}\le u,\end{cases}$$

with the threshold energy $E_{\infty}=2\sqrt{(D-1)/D}$ and

$$\mathcal{I}(u)=-\frac{u}{E_{\infty}^{2}}\sqrt{u^{2}-E_{\infty}^{2}}-\log\Bigl(-u+\sqrt{u^{2}-E_{\infty}^{2}}\Bigr)+\log E_{\infty}.$$

Both rate functions are non-decreasing and continuous, and $\mathcal{G}_{k,D}(u)<\mathcal{G}_{0,D}(u)$ for every $k>0$ and every $u<-E_{\infty}$: below the threshold, the mean number of local minima grows exponentially faster than the mean number of critical points of any fixed positive index.

```quote
Theorem 2.5 . For all $p\geq 2$ and $k\geq 0$ fixed, [...] $$\lim_{N\to\infty}\frac{1}{N}\log\mathbb{E}\mathop{\mathrm{Crt}}\nolimits_{N,k}(u)=\Theta_{k,p}(u).$$ We also provide an exponential asymptotic for the expected total number of critical values below level $Nu$. Theorem 2.8 . For all $p\geq 2$, [...] $$\lim_{N\rightarrow\infty}\frac{1}{N}\log\mathbb{E}\mathop{\mathrm{Crt}}\nolimits_{N}(u)=\Theta_{p}(u).$$
```

> [!notation]
> - $\mathcal{G}$ — the complexity of the spherical spin glass: $\mathcal{G}_{D}(u)$ for all critical points below the level $u$, and $\mathcal{G}_{k,D}(u)$ for those of index $k$.
> - $E_{\infty}$ — the threshold energy per spin, $2\sqrt{(D-1)/D}$: above it every critical point has an index that grows with the dimension.
> - $\mathcal{I}(u)$ — the rate function of the large-deviation principle for the smallest eigenvalue of a matrix of the Gaussian orthogonal ensemble.

## Proof

In [[auffinger2013random]]. The mean number of critical points of given index is written as an expectation over the $k$-th eigenvalue of a matrix of the Gaussian orthogonal ensemble by the Kac–Rice formula (Theorem 2.1 and Theorem 2.2), and the two limits are then read off the large-deviation principle for the spectrum (Theorem 2.5 and Theorem 2.8, proved in Section 4). The paper proves the large-deviation principle for the $k$-th largest eigenvalue that this needs (Appendix A). The inequality $\mathcal{G}_{k,D}<\mathcal{G}_{0,D}$ below the threshold is stated in the source just before Corollary 2.18, and restated as Corollary 4.1 of [[choromanska2015loss]].

## Remarks

- The source writes the dimension `N`, the order `p`, and the rate functions `$\Theta_p$` and `$\Theta_{k,p}$`; this wiki writes $\Lambda$ and $D$, and $\mathcal{G}$ for the rate function, because $\Theta$ is the neural tangent kernel.
- The second branch of $\mathcal{G}_{k,D}$ is the constant $\tfrac{1}{2}\log(D-1)-(D-2)/D$, which is the value the first branch takes at $u=-E_{\infty}$; [[choromanska2015loss]] transcribes it as $(D-2)/(4(D-1))$, which does not agree with the source at the threshold.
- The limits are of the mean and not of a typical landscape. The source says that it would need a control of the second moment of the count to pass from one to the other, and does not have one (Remark 2.16).
- The result is about the Hamiltonian as a random function. It names no data, target, architecture, initialization or algorithm, because the model has none of them: its only size is $\Lambda$, and that is the part of the setup the regime condition fixes.
