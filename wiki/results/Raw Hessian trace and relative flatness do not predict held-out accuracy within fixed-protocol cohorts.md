---
type: result
summary: In two 100-network cohorts, raw Hessian trace and relative flatness have no multiplicity-corrected association with held-out accuracy, and rescaling changes the raw trace up to 99 times.
rigor: empirical
provenance: published
source: "[[bennett2026are]]"
locator: "Abstract, Section 5.1 and Section 5.2"
assumes: ["[[MNIST]]", "[[Fashion-MNIST]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, regime]
quantity: ["[[Relative flatness]]", "[[Sharpness (definition)]]"]
about: ["[[Flat minima]]"]
review: draft
---

Two cohorts of $100$ networks with architecture $784 \to 64 \to 8 \to 10$ are trained, one on MNIST and one on Fashion-MNIST, with a fixed training sample and protocol and only the training seed changed; training uses stochastic gradient descent with batch size $64$, momentum $0.9$, weight decay $0$ and cross-entropy loss. The source does not report the activation function of the cohort networks. Within each cohort, the oriented Spearman correlation with held-out accuracy is $+0.091$ for raw Hessian trace on MNIST and $+0.056$ on Fashion-MNIST, and $+0.168$ and $-0.039$ for final-layer [[Relative flatness]]; after Holm correction none of these is significant (Tables 1 and 2). In a separate rescaling experiment on twelve trained three-layer ReLU networks, function-preserving layer rescalings change the raw Hessian trace by up to a factor of $99$ while preserving every prediction.

```quote
Flat minima are an account of why deep networks generalise. However flatness is a matter of form (parameters), while generalisation is of function. The same function can be a result of many different parameterisations. I demonstrate this by rescaling ReLU networks, changing raw Hessian trace by up to $99$ times while every prediction remains fixed. Raw curvature cannot identify a function-level explanation. Previous theoretical work traced generalisation to the weakness of constraints implied by function, meaning the freedom a model retains within the bounds of what it has learned to be correct. A policy is weaker when more future commitments remain compatible with what it has learned, allowing more freedom to adapt. To measure this for neural networks, I freeze the last hidden representation and ask whether each of 512 sampled label bundles can be met by a replacement affine classifier. The resulting joint completion score is invariant under invertible linear mixing and translation of feature coordinates. Across two predeclared cohorts of 100 networks, it predicts held-out accuracy with rank correlations $0.29$ and $0.47$. Raw Hessian trace and relative flatness have no multiplicity-corrected association.
```

## Method

The cohorts contain $100$ networks each, with architecture $784 \to 64 \to 8 \to 10$, trained on MNIST and Fashion-MNIST; the source does not report the activation function of these networks. Within a cohort the training sample, initialization distribution, training protocol and optimizer are fixed and only the training seed varies; training uses SGD with batch size $64$, momentum $0.9$, weight decay $0$ and cross-entropy loss. Test labels are loaded only after the training-side measurements are sealed. The source computes oriented Spearman correlations with held-out accuracy for raw Hessian trace, final-layer relative flatness after feature-variance normalization, spectral-product margin, parameter $\ell_2$ norm and a joint completion score, with permutation tests, bootstrap intervals and Holm correction across the baseline tests. In a separate experiment, twelve trained three-layer ReLU networks are transformed by two positive layer rescalings that preserve the function.

## Remarks

- The paper does not prove that invariant flatness measures cannot predict generalization; it reports no multiplicity-corrected association for raw Hessian trace and relative flatness in its cohorts, where the architecture, sample and training protocol are fixed.
- The cohorts vary only the training seed within one architecture and one sample; the paper says algorithm-level performance would additionally average over training samples and training randomness.
