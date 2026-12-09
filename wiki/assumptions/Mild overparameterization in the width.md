---
type: assumption
summary: The network width is a fixed power of the number of samples divided by the square of the smallest nonzero eigenvalue of the data Gram matrix, and the number of samples is large enough relative to the alignment of the targets.
axis: regime
source: "[[li2022analyzing]]"
locator: "Theorem 3"
review: draft
---

Let $n$ be the number of training samples, $m$ the width of the [[Two-layer linear network (definition)|two-layer linear network]], $\lambda_r$ the smallest nonzero eigenvalue of the data Gram matrix $X^\top X$, and $\kappa$ the constant of [[Targets aligned with the data Gram matrix]]. The condition of [[li2022analyzing]]'s Theorem 3 is

$$m = \Omega\!\left(\frac{n^2}{\lambda_r^2}\right), \qquad n = \max\left\{\Omega\!\left(\frac{\lambda_r}{\kappa^2}\right), \Omega\!\left(\frac{\lambda_r^2}{\kappa^2}\right), \Omega\!\left(\frac{\lambda_r^2}{\kappa^4 \varepsilon^2}\right), \Omega\!\left(\frac{\lambda_r^4}{\kappa^4 \varepsilon^2}\right)\right\}$$

for every $\varepsilon > 0$, where the $\Omega$ hides constants that do not depend on $n$, $m$ or $\lambda_r$.

> [!notation]
> - $\varepsilon$ — the accuracy parameter of Theorem 3: the scale of the residual at which the sharpness stops rising.

```quote
Suppose $\lambda_{r}=\lambda_{\min}(\mathbf{X}^{\top}\mathbf{X})>0,\lambda_{1}=\lambda_{\max}(\mathbf{X}^{\top}\mathbf{X})=\Theta(n)$. For any $\epsilon>0$, if $m=\Omega(\frac{n^{2}}{\lambda_{r}^{2}})$, and $n=\max\{\Omega(\frac{\lambda_{r}}{\kappa^{2}}),\Omega(\frac{\lambda_{r}^{2}}{\kappa^{2}}),\Omega(\frac{\lambda_{r}^{2}}{\kappa^{4}\epsilon^{2}}),\Omega(\frac{\lambda_{r}^{4}}{\kappa^{4}\epsilon^{2}})\}$, we have the following properties for $t=1,2,...,t_{0}-1$ where $t_{0}$ is the time when $\|{\bm{D}}(t)\|^{2}=O(\epsilon^{2})$ or $\lambda_{\max}({\bm{M}}^{*}(t))>1/\eta$ for the first time.
```

## Remarks

- This is the regime condition of Theorem 3 of [[li2022analyzing]], stated there as part of the theorem rather than as a named assumption; the note records it as a condition so that the theorem's note can name it.
- The width bound is polynomial in $n / \lambda_r$: the source writes in its Remark 3 that the proof requires mild over-parameterization $m = \Omega(n^2)$, and that the analysis does not necessarily require the NTK regime and can go beyond it.
- The second part ties the number of samples to the target alignment $\kappa$ and to the accuracy $\varepsilon$ at which the sharpness is tracked; it is a condition on how large the data must be for the theorem to apply.
- The theorem's statement also writes the order of the largest eigenvalue of the data Gram matrix, $\lambda_{\max}(X^\top X)=\Theta(n)$, alongside the labels $y_i = \pm 1$; the wiki records that condition as [[Binary labels and a Gram matrix of order n]], which the theorem's note names among its conditions.
