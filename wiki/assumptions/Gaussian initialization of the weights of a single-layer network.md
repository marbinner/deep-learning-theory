---
type: assumption
summary: The weights start as an isotropic Gaussian of a variance that the experimenter fixes, independently of the data.
axis: initialization
source: "[[mignacco2020dynamical]]"
locator: "Section 3"
review: draft
---

The weight vector of the single-layer network is drawn at initialization from an isotropic Gaussian,

$$w_0\sim\mathcal{N}(0,R\,I_d),$$

where $R>0$ is the variance of each coordinate, and it is drawn independently of the training data.

```quote
We consider the following initialization of the weight vector
${\bf w}(0)\sim\mathcal{N}({\bf 0},{\bf I}_{d}R)$, where $R>0$ is a parameter that tunes the average length of the
weight vector at the beginning

```

## Remarks

- The source writes the variance as `R`; this note keeps it as $R$, because $R$ is the risk elsewhere in the wiki only where a page uses both, and no statement here does.
- The derivation needs only that the initial distribution be separable across coordinates and independent of the data, and the source says its equations generalise to another such distribution (Section 3).
