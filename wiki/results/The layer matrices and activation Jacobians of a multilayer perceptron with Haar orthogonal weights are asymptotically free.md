---
type: result
summary: In a multilayer perceptron with independent Haar orthogonal weights, the weight matrices and the activation Jacobians are asymptotically free as the width tends to infinity, almost surely.
rigor: proved
kind: theorem
provenance: published
source: "[[collins2022asymptotic]]"
locator: "Theorem 4.1"
assumes: ["[[Independent Haar orthogonal weights]]", "[[Width tending to infinity at a fixed depth]]"]
independent-of: [data, target, objective, algorithm]
uses: ["[[Asymptotic freeness]]", "[[S-transform]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Free probability and random matrices]]"]
review: draft
---

> [!notation]
> - $D^{(l)}$ — the diagonal matrix of the activation derivatives at layer $l$, the derivative of $\varphi$ applied entrywise at the layer's pre-activations.

Let a [[Multilayer perceptron]] of depth $L$ have width $N$ at every layer, each weight matrix $W^{(l)}$ drawn independently from the Haar probability measure on the orthogonal group and scaled by a deterministic constant $\sigma_{w,l}$ ([[Independent Haar orthogonal weights]]), and let the activation $\varphi$ satisfy the paper's conditions (a1)–(a5), which hold for ReLU, shifted ReLU, hard tanh, tanh, sigmoid, SiLU and erf. Suppose the tuple $(D^{(1)}, \dots, D^{(L)})$ has a limit joint distribution almost surely as $N \to \infty$. Then, almost surely, the families

$$(W^{(1)}, (W^{(1)})^\top), \dots, (W^{(L)}, (W^{(L)})^\top), \quad (D^{(1)}, \dots, D^{(L)})$$

are [[Asymptotic freeness|asymptotically free]] as $N \to \infty$: the joint moments of any product of entries from the families converge to the moments that freeness prescribes, as if the matrices were freely independent non-commutative random variables.

```quote
Theorem 4.1. Assume that $(D_{1},\dots,D_{L})$ has the limit joint distribution almost surely. Then the families $(W_{1},W_{1}^{\top}),\dots(W_{L},W_{L}^{\top})$, and $(D_{1},\dots,D_{L})$ are asymptotically free as $N\to\infty$ almost surely.
```

## Proof

The source proves it in Section 4 of [[collins2022asymptotic]]. The key step is an invariance of the network: the orthogonal matrices that fix the hidden units of each layer leave the multilayer perceptron unchanged, and when the weights are Haar orthogonal the Jacobian is unchanged by the replacement, so each weight matrix can be replaced by a Haar orthogonal random matrix independent of the activation Jacobians; the freeness of independent Haar unitaries then gives the result. Two further propositions (Propositions 4.2 and 4.3) drop the assumption on the limit joint distribution of $(D^{(l)})$ for the cases needed by dynamical isometry and by the Fisher information matrix: the source's Section 4 says the second and third of its results "do not assume the existence of the limit joint moments of $(D_{\ell})_{\ell}$".

## Remarks

- This is the freeness that the free-probability analyses of the spectra of layerwise Jacobians had to assume. The source states that Corollary 5.1 of the paper, the multiplicative formula for the S-transform of the layerwise Jacobian, "is a resolution of an unproven result in [18]", the paper's reference [18] being Pennington, Schoenholz and Ganguli, "The emergence of spectral universality in deep networks" (AISTATS 2018), which this wiki has no paper note for; its Section 1.2 also says asymptotic freeness "is weaker than the assumption of the forward-backward independence that research of dynamical isometry assumed".
- The source's introduction says several works "prove or treat the asymptotic freeness with Gaussian initialization [6, 29, 30, 16]", and its Section 6 singles out [6] and [29, 30] as proving it for Gaussian initialization; its own proof, relying on the orthogonal invariance of the weight matrices, "covers and generalizes the GOE case". The result is for Haar orthogonal weights and is asymptotic in the width at fixed depth, and it says nothing about trained networks.
- The theorem is the hypothesis that makes the S-transform machinery of the [[Free probability and random matrices]] page applicable to a whole network: with freeness, the spectrum of a product of the layer matrices is computed from the spectra of the factors, by the multiplicative property of the S-transform.