---
type: assumption
summary: "Each observation is a low-rank Gaussian signal with an orthonormal feature matrix plus isotropic Gaussian background noise."
axis: data
models: ["[[Spiked covariance model]]"]
source: "[[ichikawa2023learning]]"
locator: "Section 3, Eq. (3)"
review: draft
---

Each observation is generated from a Gaussian spiked covariance model:

$$x_i = \sqrt{\frac{\rho}{d}}\,F c_i + \sigma_{\mathrm{noise}}\,\xi_i,$$

where $F$ is a deterministic unknown feature matrix with orthonormal columns, $c_i$ is drawn from a standard normal distribution, $\xi_i$ has independent standard normal components, $\rho$ is the signal strength and $\sigma_{\mathrm{noise}}$ is the noise standard deviation. The source calls the model the spiked covariance model and uses it to represent a low-dimensional signal in high-dimensional noise.

```quote
We consider that the real dataset $\mathcal{D}=\{{\bm{x}}^{\mu}\}$ with $\mu=1,\ldots,P$, drawn according to the generative model given by the following:

$${\bm{x}}^{\mu}=\sqrt{\frac{\rho}{N}}W^{\ast}\bm{c}^{\mu}+\sqrt{\eta}{\bm{n}}^{\mu},$$

(3)

where $W^{\ast}\in\mathbb{R}^{N\times M^{\ast}}$ is a deterministic unknown feature matrix with $M^{\ast}$ features, ${\bm{c}}^{\mu}\in\mathbb{R}^{M^{\ast}}$ is a random vector drawn from a standard normal distribution ${\mathcal{N}}({\bm{0}}_{M},I_{M})$, ${\bm{n}}^{\mu}$ is a background noise vector whose components are i.i.d from the standard normal distribution $\mathcal{N}({\bm{0}}_{N},I_{N})$, and $\eta\in\mathbb{R}$ and $\rho\in{\mathbb{R}}$ are the scalar parameters that control the strength of the noise and signal, respectively.
```

> [!notation]
> - $F$ — the deterministic unknown feature matrix with orthonormal columns; the source writes it `W^\ast`.
> - $c_i$ — the standard Gaussian feature vector of observation $i$; the source writes it `c^\mu`.
> - $\xi_i$ — the standard Gaussian background noise vector of observation $i$; the source writes it `n^\mu`.
> - $\rho$ — the signal strength of the low-rank component; the source writes it `\rho`.
> - $\sigma_{\mathrm{noise}}$ — the standard deviation of the isotropic background noise; the source writes the noise strength as `\eta`, which this wiki reserves for the learning rate.

## Remarks

The source assumes without loss of generality that the feature matrix has orthonormal columns after absorbing a rotation into the Gaussian feature vector (Section 3). The data covariance is an isotropic noise covariance plus a low-rank spike, which is the setting of [[Spiked covariance model (definition)]] up to scaling by the noise variance.
