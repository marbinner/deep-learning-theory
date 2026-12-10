---
type: result
summary: The ancestral sampling of DDPM is one discretization of the reverse-time VP SDE, and reverse diffusion samplers discretize the reverse-time SDE in the same way as the forward one for any forward discretization.
rigor: proved
kind: proposition
provenance: published
source: "[[song2021score]]"
locator: "Section 4.2, Appendix E"
assumes: []
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
shows: []
quantity: []
uses: ["[[Forward diffusion process]]", "[[Reverse diffusion process]]"]
models: []
architectures: ["[[Diffusion models]]"]
review: draft
---

For a [[Forward diffusion process]] with a given discretization, the [[Reverse diffusion process|reverse-time SDE]] can be discretized in the same way as the forward one, giving a family of samplers that the paper calls reverse diffusion samplers; they are derived given the forward discretization ([[song2021score]], Section 4.2 and Appendix E). The ancestral sampling of [[ho2020denoising]] is one special case of this: it corresponds to one discretization of the reverse-time variance-preserving SDE. The paper reports that reverse diffusion samplers perform slightly better than ancestral sampling for both the SMLD and DDPM models on CIFAR-10 (Table 1).

The result is a statement about the relationship between discretizations of the same continuous process, not a bound on the sampling error: any discretization converges to the reverse-time SDE as the step size goes to zero, and the choice of discretization changes the constants, not the limit. The paper gives no theorem about the rate of convergence of a given discretization.

```quote
Ancestral sampling, the sampling method of DDPM (Eq. 4), actually corresponds to one special discretization of the reverse-time VP SDE (Eq. 11) (see Appendix E). [...] To remedy this, we propose reverse diffusion samplers (details in Appendix E), which discretize the reverse-time SDE in the same way as the forward one, and thus can be readily derived given the forward discretization. As shown in Table 1, reverse diffusion samplers perform slightly better than ancestral sampling for both SMLD and DDPM models on CIFAR-10.
```

## Proof

The source states the result in Section 4.2 and derives the reverse diffusion samplers in Appendix E from the forward discretization; the derivation applies the same step size and the same coefficient structure to the reverse-time SDE as to the forward SDE. The ancestral sampling of [[ho2020denoising]] is the special case of the VP SDE with the step size of the DDPM chain.

## Remarks

- The result connects the discrete [[ho2020denoising]] chain to the continuous framework of [[song2021score]]: the DDPM sampling rule is not a separate algorithm but one discretization of the reverse-time SDE.
- The same observation is the reason the [[Probability flow ODE]] has a deterministic sampler with the same marginals: the ODE is the zero-noise limit of the reverse-time SDE, and its discretizations are the deterministic samplers of [[karras2022elucidating]].