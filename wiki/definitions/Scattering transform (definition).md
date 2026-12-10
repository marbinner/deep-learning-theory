---
type: definition
kind: procedure
axis: architecture
summary: A fixed representation that cascades wavelet convolutions and modulus nonlinearities along frequency paths and averages the result with a low-pass window.
source: "[[mallat2012group]]"
locator: "Definitions 2.2 and 2.4"
review: draft
---

A **scattering transform** maps a signal to a family of locally averaged wavelet-modulus coefficients. Let $x$ be a square-integrable signal on $\mathbb{R}^d$, and let $\psi_\nu$ be the wavelet at the scale-rotation index $\nu$, obtained by dilating and rotating one band-pass filter. Write $U[\nu]x=|x\star\psi_\nu|$ for the modulus of the wavelet coefficient at the index $\nu$. For a path $q=(\nu_1,\dots,\nu_k)$ of length $k$ the scattering propagator is the ordered composition

$$U[q]x = U[\nu_k]\cdots U[\nu_1]x,$$

with $U[\emptyset]x=x$. For a scale $2^J$ and a low-pass window $g$, the windowed scattering coefficient along $q$ is

$$\Phi_J[q]x(u) = \int U[q]x(v)\,g_{2^J}(u-v)\,\mathrm{d}v, \qquad g_{2^J}(u)=2^{-dJ}g(2^{-J}u).$$

The scattering transform is the family $\{\Phi_J[q]x\}$ over the paths whose indices lie in $\Lambda_J=\{\nu:|\nu|>2^{-J}\}$, with $\Phi_J[\emptyset]x=x\star g_{2^J}$. Each coefficient is a function of the window position $u$; when the window is the whole signal the transform is the integral of $U[q]x$, normalised by the response to a Dirac impulse.

> [!notation]
> - $u$ — a spatial position in $\mathbb{R}^d$.
> - $v$ — a spatial position, the integration variable of the averaging window.
> - $\nu$ — a scale-rotation index of a wavelet: a dyadic scale together with a rotation.
> - $\psi_\nu$ — the wavelet at the index $\nu$.
> - $q$ — a path: an ordered sequence $(\nu_1,\dots,\nu_k)$ of indices.
> - $U[q]$ — the scattering propagator along the path $q$, a cascade of wavelet convolutions and moduli.
> - $J$ — the exponent of the averaging scale $2^J$.
> - $g$ — the low-pass averaging window, normalised so that $\int g(u)\,\mathrm{d}u=1$; $g_{2^J}$ is its dilation by $2^J$.
> - $\Phi_J[q]$ — the windowed scattering coefficient along the path $q$ at scale $2^J$.
> - $\Lambda_J$ — the indices whose scale is greater than $2^{-J}$.

```quote
Let $J\in{\mathbb{Z}}$ and ${\mathcal{P}}_{J}$ be the set of finite paths $p=(\lambda_{1},...,\lambda_{m})$ with $\lambda_{k}\in{\Lambda}_{J}$ and hence $|\lambda_{k}|=2^{j_{k}}>2^{-J}$. A windowed scattering transform is defined for all $p\in{\mathcal{P}}_{J}$ by $$S_{J}[p]f(x)=U[p]f\star\phi_{2^{J}}(x)=\int U[p]f(u)\,\phi_{2^{J}}(x-u)\,du~.$$
```

## Remarks

- The source writes the low-pass window as `\phi_{2^J}` and the path as `p`; this wiki writes the window $g$ and the path $q$, because $\varphi$ is the activation and $p$ is the number of parameters.
- The source defines the unwindowed scattering transform in Definition 2.3 and the windowed one in Definition 2.4. The definition above is the windowed form; the unwindowed form is its limit as the window grows, equation (23) of the source.
- The transform is fixed: the wavelets are chosen, not learned from data. The first layer of coefficients is a local average of wavelet moduli; the later layers recover the frequencies that the average removes.
