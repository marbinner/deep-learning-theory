---
type: foundation
aliases: [Marchenko-Pastur theorem, MP law]
summary: "The limiting spectrum of the sample covariance of pure noise: where its eigenvalues live, how dense they are, and what that says about the interpolation threshold."
home: "[[Foundations]]"
prerequisites: ["[[Singular value decomposition]]"]
image: double-descent-least-squares
review: draft
---

> [!claim]
> The eigenvalues of the sample covariance of $n$ pure noise inputs in $p$ dimensions, with $p/n \to \gamma$, fill the interval from $(1 - \sqrt{\gamma})^2$ to $(1 + \sqrt{\gamma})^2$, and crowd against zero exactly at $\gamma = 1$. Noise has a spectrum, and its shape is set by one number.

**Marchenko–Pastur law** is the name of the limiting distribution of the eigenvalues of the sample covariance of a matrix of pure noise. It answers a question that the rest of this wiki keeps asking: when a design matrix is drawn at random, how are its singular values spread? The answer is a density on an interval whose edges are set by the ratio of parameters to samples, and it is the reason the interpolation threshold of [[Linear regression]] is where it is. The law is the spectrum of the null model — the covariance of inputs that carry no signal — and it is the baseline against which the spectrum of a real covariance is read.

```widget
id: double-descent-least-squares
caption: The risk of the [[minimum-norm least squares estimator]] against the ratio $p/n$ of parameters to samples, for isotropic inputs. The curve is the limit in [[Asymptotic risk of minimum-norm least squares with isotropic features]]; the dots are a simulation at finite $n$. The divergence at $p/n = 1$ is the point at which the lower edge of the [[Marchenko-Pastur distribution]] reaches zero, so that the sample covariance is almost singular and the fit amplifies the label noise.
```

## Definition

The law is a distribution on the eigenvalues of the sample covariance of the inputs. It is stated in this wiki once, as a definition.

![[Marchenko-Pastur distribution]]

Two facts about it are used over and over. The first is that the spectrum has two edges, $\gamma_-$ and $\gamma_+$, and the lower one reaches zero exactly at $\gamma = 1$. The second is that the spectrum is not only a density: when there are more parameters than samples, a fraction $1 - 1/\gamma$ of the eigenvalues is exactly zero, and the rest fill the interval.

## Facts used in this wiki

Three consequences of the law carry weight in the rest of the wiki.

**The edges of the spectrum.** The non-zero eigenvalues of the sample covariance fill $[(1 - \sqrt{\gamma})^2,\, (1 + \sqrt{\gamma})^2]$, and the lower edge reaches zero exactly at $\gamma = 1$. This is the statement that [[Double descent]] uses to explain why the risk diverges at the interpolation threshold: label noise enters the minimum-norm estimator through the inverses of the singular values, and at $\gamma = 1$ the smallest of them is almost zero.

![[The empirical spectrum of an isotropic sample covariance follows the Marchenko-Pastur law]]

**The kernel of the design matrix.** When $p > n$, the sample covariance has $p - n$ eigenvalues that are exactly zero: the samples span only an $n$-dimensional subspace of $\mathbb{R}^p$. This is why the minimum-norm estimator is the one that fits the data without moving outside that subspace, and why the bias of the estimator above the threshold is the part of the signal that lies outside it.

**The spectrum of the noise, as a reference.** A covariance with signal has eigenvalues that sit above those of the null model. The law is therefore the baseline against which the spectrum of a real covariance is read: the eigenvalues of the data covariance split into a few that carry signal and a tail that the null model would fill, and how that tail is spread is what [[Effective rank of a covariance]] measures.

## Where it is used

- [[Double descent]] uses the edges of the spectrum to explain the divergence of the risk at the interpolation threshold, and the fall of the variance beyond it.
- [[Linear regression]] uses the law as the spectrum of its null model, and the exact risk in [[Asymptotic risk of minimum-norm least squares with isotropic features]] is computed from it.
- The result on the test error of a [[deep linear network]] uses the law for the singular values of the noise in the training data, which sets the interval on either side of $1$ that the student's modes are learned against.
- [[Random matrix theory]] is the framework that proves it, and the law is its most quoted entry.