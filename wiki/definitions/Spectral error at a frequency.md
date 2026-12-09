---
type: definition
kind: quantity
summary: The relative difference between the Fourier coefficients of a network output and of the target at one frequency.
source: "[[xu2020frequency]]"
locator: "Section 2"
review: draft
---

Let $f_t$ be the output of a network after $t$ training steps, $f^\star$ the target function, and $\tilde f_t(\omega)$ and $\tilde f^\star(\omega)$ their [[frequency of a function|Fourier coefficients]] at the frequency $\omega$. The **spectral error** at $\omega$ is

$$\Delta_t(\omega)=\frac{\lvert \tilde f_t(\omega)-\tilde f^\star(\omega)\rvert}{\lvert \tilde f^\star(\omega)\rvert},$$

for a frequency at which $\tilde f^\star(\omega)\neq 0$. It is the relative error of the network at that one frequency.

> [!notation]
> - $\Delta_t(\omega)$ — the spectral error at the frequency $\omega$ after $t$ training steps.

## Remarks

The source writes `\Delta_F(k)` for this quantity. A low-frequency component is learned before a high-frequency one when $\Delta_t$ falls to a given value first at the smaller $\lVert\omega\rVert$.