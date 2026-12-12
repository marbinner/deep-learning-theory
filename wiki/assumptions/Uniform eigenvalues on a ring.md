---
type: assumption
axis: initialization
summary: The eigenvalues of the diagonal recurrent matrix of a linear recurrent network are drawn independently and uniformly on the ring of the complex plane between two radii.
source: "[[orvieto2023resurrecting]]"
locator: "Lemma 2"
review: draft
---

The recurrent matrix of a [[Linear recurrent network (definition)|linear recurrent network]] is diagonal, $A = \operatorname{diag}(\zeta_1, \dots, \zeta_m)$, and its eigenvalues are drawn independently from the uniform distribution on the ring $\{\zeta \in \mathbb{C} : r_{\min} \le |\zeta| \le r_{\max}\}$, with $0 \le r_{\min} \le r_{\max} \le 1$: each eigenvalue is $\exp(-\nu + \mathrm{i}\vartheta)$ with $\nu = -\frac{1}{2}\log\bigl(u_1 (r_{\max}^2 - r_{\min}^2) + r_{\min}^2\bigr)$ and $\vartheta = 2\pi u_2$ for two independent draws $u_1, u_2$ uniform on $[0,1]$. The radius is thus uniform in $|\zeta|^2$ on $[r_{\min}^2, r_{\max}^2]$ and the phase uniform on $[0, 2\pi)$. With $r_{\min} = 0$ and $r_{\max} = 1$ this is the spectrum that the source's Theorem 1 says [[Glorot initialization]] of a dense linear recurrent matrix produces in the limit of large width.

> [!notation]
> - $\mathbb{C}$ — the field of complex numbers.
> - $\zeta_j$ — the $j$-th eigenvalue of a diagonal recurrent matrix; the source writes it $\lambda$ and gathers them in `Λ`.
> - $u_1$, $u_2$ — the two independent uniform draws on $[0,1]$ from which one eigenvalue of the ring is computed.
> - $r_{\min}$ — the inner radius of the ring the eigenvalues are drawn on; the source writes it `r_min`.
> - $r_{\max}$ — the outer radius of the ring; the source writes it `r_max`.
> - $\nu_j$ — the log-magnitude of the $j$-th eigenvalue before the phase is added; the source writes it `\nu`.
> - $\vartheta_j$ — the phase of the $j$-th eigenvalue, uniform on $[0, 2\pi)$; the source writes it `\theta`, a symbol this wiki reserves for trainable parameters.

```quote
Let $u_{1},u_{2}$ be independent uniform random variables on the interval $[0,1]$. Let $0\leq r_{\min}\leq r_{\max}\leq 1$. Compute $\nu=-\frac{1}{2}\log\left(u_{1}(r_{\max}^{2}-r_{\min}^{2})+r_{\min}^{2}\right)$ and $\theta=2\pi u_{2}$. Then $\exp(-\nu+i\theta)$ is uniformly distributed on the ring in $\mathbb{C}$ between circles of radii $r_{\min}$ and $r_{\max}$.
```

## Remarks

- The source states Lemma 2 as a sampling recipe and proves that it gives the uniform distribution on the ring (Appendix F.1); the condition above is the distribution it defines, for the radii the experiments use.
- The source derives the need for this initialization from its Theorem 1, the strong circular law: a real matrix with i.i.d. Gaussian entries of variance `1/N` in the state size of the source — the [[Glorot initialization]] of a dense recurrent matrix — has an empirical spectral measure that converges to the uniform measure on the unit disk, so the diagonal form that has the same spectrum draws its entries uniformly on the disk ($r_{\min} = 0$, $r_{\max} = 1$).
- The source tunes $r_{\min}$ and $r_{\max}$ away from $[0,1]$ to move the initialization closer to the unit circle, which the experiments of Section 3.3 and Table 5 connect to long-range performance: without enforced stability performance starts to degrade as $r_{\max}$ increases past $0.9$ on the sCIFAR task, and with stability enforced performance improves up to $r_{\max} = 0.99$.
- The condition fixes the eigenvalues of the recurrent matrix only. The source initializes the input and output matrices by [[Glorot initialization]] on their real and imaginary parts, with halved variance per component (Section 3.2.2).
- A related but different initialization is the Skew-Hippo initialization of [[gupta2022diagonal]], which draws the eigenvalues from the eigenvalues of the normal part of the normal-plus-low-rank form of the HiPPO matrix rather than uniformly on a ring; the source of this note reports that uniform initialization on the disk is sufficient to reach performance close to the more complex deep state-space models on the remaining LRA tasks (Section 4, "Structured initialization is not necessary").