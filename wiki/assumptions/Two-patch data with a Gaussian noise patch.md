---
type: assumption
summary: "Two-patch data of a binary classification problem: one patch carries the signed signal of the label and the other a Gaussian noise vector orthogonal to the signal."
axis: data
source: "[[cao2022benign]]"
locator: "Definition 3.1"
models: ["[[Two-layer network]]"]
review: draft
---

Each of the $n$ training points is a pair of patches $(x_1, x_2)$ with a binary label $y \in \{\pm 1\}$. One patch is the **signal patch** $y\mu$, a signed multiple of a fixed signal direction $\mu$, and the other is the **noise patch** $\xi$, drawn from the Gaussian distribution $\mathcal{N}(0, \sigma_{\mathrm{p}}^2 (\mathrm{I} - \mu\mu^\top \lVert\mu\rVert_2^{-2}))$, so that the noise patch is orthogonal to the signal. When the dimension $d$ is large the noise patch has norm close to $\sigma_{\mathrm{p}}\sqrt d$, and the **signal-to-noise ratio** is

$$\mathrm{SNR} = \frac{\lVert\mu\rVert_2}{\sigma_{\mathrm{p}}\sqrt d}.$$

The Bayes risk of the model is zero: the label is determined by the signal patch.

```quote
Our data generation model is inspired by image data, where the inputs consist of different patches, and only some of the patches are related to the class label of the image. In detail, the patch assigned as $y\cdot\bm{\mu}$ is the signal patch that is correlated to the label of the data, and the patch assigned as $\bm{\xi}$ is the noise patch that is independent of the label of the data and therefore is irrelevant for prediction. We assume that the noise patch is generated from the Gaussian distribution $N(\mathbf{0},\sigma_{p}^{2}\cdot(\mathbf{I}-\bm{\mu}\bm{\mu}^{\top}\cdot\|\bm{\mu}\|_{2}^{-2}))$ to ensure that the noise vector is orthogonal to the signal vector $\bm{\mu}$ for simplicity. Note that when the dimension $d$ is large, $\|\bm{\xi}\|_{2}\approx\sigma_{p}\sqrt{d}$ by standard concentration bounds. Therefore, we can treat $\|\bm{\mu}\|_{2}/(\sigma_{p}\sqrt{d})\approx\|\bm{\mu}\|_{2}/\|\bm{\xi}\|_{2}$ as the signal-to-noise ratio. For the ease of discussion, we denote $\mathrm{SNR}=\|\bm{\mu}\|_{2}/(\sigma_{p}\sqrt{d})$. Note that the Bayes risk for learning our model is zero.
```

> [!notation]
> - $\mu$ — the signal direction: the vector that the signal patch of every point is a signed multiple of; the source writes it in bold as `\bm{\mu}`.
> - $\xi$ — the noise patch: the Gaussian vector orthogonal to the signal; the source writes it in bold as `\bm{\xi}`.
> - $\mathrm{SNR}$ — the signal-to-noise ratio $\lVert\mu\rVert_2/(\sigma_{\mathrm{p}}\sqrt d)$; the source writes it upright as `\mathrm{SNR}`.
> - $\sigma_{\mathrm{p}}$ — the standard deviation of the noise patch; the source writes it `\sigma_{p}`, and the wiki writes the subscript upright because $p$ alone is the number of parameters.
> - $\mathrm{I}$ — the identity matrix of the ambient dimension; the source writes it upright as `\mathbf{I}`.
> - $x_1$, $x_2$ — the two patches of one point, one of them the signal patch and the other the noise patch; the source writes the input in bold as `\mathbf{x}`.

## Remarks

- This is the data model of [[cao2022benign]]; its Definition 3.1, and every theorem after it holds under it.
- The model has two patches, and a classifier can fit the training data either through the signal or through the noise vectors of the training points, which is what makes it a useful model for the population loss of overfitted classifiers (Section 3 of the source).
- The source notes that label-flip noise can be added to make the Bayes risk nonzero without changing the message of the paper (Section 3).
- The source writes the noise patch in bold and the norm with `\|`; this wiki writes them $ξ$ and $\lVert \xi \rVert$.