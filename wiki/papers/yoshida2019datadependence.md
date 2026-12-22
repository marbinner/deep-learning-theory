---
type: paper
title: "Data-Dependence of Plateau Phenomenon in Learning with Neural Network --- Statistical Mechanical Analysis"
authors: ["Yuki Yoshida", "Masato Okada"]
year: 2019
venue: "NeurIPS 2019"
arxiv: "2001.03371"
summary: "Closed equations for online SGD on two-layer networks with inputs of any covariance, in which plateaus are short when the covariance has small and dispersed eigenvalues."
review: draft
---

## What it shows

- **Section 3.1**: for Gaussian inputs with covariance $\Sigma$, the overlaps of the weights of a two-layer student and teacher in the metric $\Sigma^e$ depend on those in the metric $\Sigma^{e+1}$. If $\Sigma$ has a finite number of distinct eigenvalues, the system closes with the overlaps of as many orders as there are distinct eigenvalues, because a polynomial of this degree in $\Sigma$ is zero (equation 8).
- **Section 3.2 and later**: solving the equations shows that plateaus are less visible when the covariance has small and dispersed eigenvalues.

## Limits

- The equations hold for one pass over fresh Gaussian examples in the limit of many inputs. The derivation is that of statistical mechanics and not a proof.
- The paper does not ask whether fewer order parameters could be enough.

> [!notation]
> - $e$ — the order of an overlap.
