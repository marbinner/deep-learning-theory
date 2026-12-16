---
type: result
summary: On gender-labelled GloVe representations, accuracy on the original data is above 99% with every kernel, and the source also states that accuracy is above 99% if the erasure function is linear.
rigor: empirical
provenance: published
source: "[[ravfogel2022kernelized]]"
locator: "Section 1 and Section 5"
assumes: ["[[Gender-labelled word representations]]", "[[Kernel SVM and MLP adversaries]]"]
unreported: [initialization, objective, regime]
about: ["[[Concept erasure]]"]
review: draft
---

On gender-labelled GloVe representations, gender prediction accuracy on the original representations, prior to any intervention, is above 99% with every kernel, including the linear kernel; the source states in Section 1 that a kernelized adversary can classify gender with over 99% accuracy if the erasure function $r$ is linear. The source takes this as concrete evidence that gender is encoded nonlinearly in the representations.

```quote
Empirically, we experiment with gender erasure from GloVe and BERT representations. We show that a kernelized adversary can classify the gender of the representations with over 99% accuracy if $r(\cdot)$ is taken to be a linear function. This gives us concrete evidence that gender is indeed encoded non-linearly in the representations. [...] As a baseline, we note that gender prediction accuracy on the original representations, prior to any intervention, is above 99% with every kernel, including the linear kernel. This means that the gender concept is linearly separable in the original input space.
```

> [!notation]
> - $r$ — an erasure function from a representation to an edited representation.

## Method

The gender-classification experiments use static GloVe vectors from the dataset of Ravfogel et al. (2020), normalized to unit norm and labelled for binary male-biased or female-biased gender, and adversary classifiers built from polynomial, RBF, Laplace, linear, sigmoid and combined kernels as well as a one-hidden-layer MLP (Sections 4 and 5). BERT `[CLS]` representations of Bias-in-Bios biographies are used in the extrinsic profession-prediction evaluation (Section 6.2), where the source reports profession accuracy and not a gender-classification accuracy. Section 5 reports the above-99% gender-prediction accuracy on the original GloVe representations before any intervention, with every kernel; the linear-erasure statement is made in Section 1.

## Remarks

- The note records both the Section 1 statement about a linear erasure function and the Section 5 baseline on the original representations; Section 5 does not report a gender-classification accuracy on BERT.
- The paper states that gender prediction accuracy on the original representations is above 99% with every kernel, including the linear kernel, and that this means gender is linearly separable in the original input space (Section 5).