---
type: result
summary: If every image is kept only when several independent labellers agree, the likelihood of a kept image is the single-labeller likelihood raised to the number of labellers.
rigor: heuristic
provenance: published
source: "[[aitchison2021statistical]]"
locator: "Section 3 and Section 4, Equation (6)"
assumes: ["[[Unanimous consensus curation]]", "[[Cross-entropy loss]]"]
independent-of: [data, architecture, initialization, algorithm, regime]
uses: ["[[Tempered posterior]]"]
explains: ["[[Cold posterior effect]]"]
review: draft
---

Under the unanimous-consensus model of dataset curation, the likelihood of a kept example is the single-labeller likelihood raised to the number of independent labellers. For a categorical likelihood this is a likelihood-tempered posterior whose tempering constant is the inverse of the number of labellers, while the prior is not scaled. The source stresses that this is only a potential explanation: the full generative model also contains the probability that consensus fails, and when the discarded images are unknown the exact likelihood requires marginalizing over them, so the optimal tempering constant is not expected to equal the inverse of the number of labellers.

```quote
$\displaystyle\operatorname{P}\left(Y\mkern 2.0mu{=}\mkern 1.0muy|X,\theta\right)$
$\displaystyle=\operatorname{P}\left(\{Y_{s}\mkern 2.0mu{=}\mkern 1.0muy\}_{s=1}^{S}|X,\theta\right)=\prod_{s=1}^{S}\operatorname{P}\left(Y_{s}\mkern 2.0mu{=}\mkern 1.0muy|X,\theta\right)=\operatorname{P}\left(Y_{s}\mkern 2.0mu{=}\mkern 1.0muy|X,\theta\right)^{S}$

(6)

where we have assumed labellers are IID.
This would appear to directly give an account of tempering, as we have taken the single-labeller likelihood to the power $S$, which is equivalent to setting $\lambda=1/S$.
```

## Derivation

Let each of the labellers be independent and identically distributed with label probability $p$ for the true class given the input and parameters. The probability that all agree on that class is the product of their probabilities, hence the single-labeller probability raised to the number of labellers (Equation (6)). For a categorical model the contribution of a kept example to the log-likelihood is therefore the number of labellers times the single-labeller log-likelihood, which is the same as dividing the log-likelihood by the inverse of that number; if the prior is left unscaled this is likelihood tempering. The no-consensus term of Equation (7) carries further information about the parameters and cannot be dropped; the source notes that marginalizing over the discarded inputs and using the curated distribution at test time are required for the correspondence to be exact (Section 4).

## Remarks

- [[noci2021disentangling]] implement a synthetic version in which trained networks play the role of the labellers and find the effect only when both training and test sets are curated.
- The source tests the prediction on synthetic Gaussian process data, Galaxy Zoo 2 and CIFAR-10H (Sections 5.1 to 5.3).
