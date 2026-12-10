---
type: result
summary: In a two-hidden-unit committee machine with Gaussian weights, specialization is continuous at sample complexity 2.04; with binary weights, at 1.58, and perfect generalization arrives at 1.99, whose information-theoretic location is 1.54.
rigor: heuristic
provenance: published
source: "[[aubin2019committee]]"
locator: "Section 4.1, Figures 2"
assumes: ["[[Teacher committee machine on Gaussian inputs]]", "[[Binary teacher and student weights in the committee machine]]", "[[Isotropic Gaussian covariates]]", "[[Proportional asymptotics]]", "[[Committee machine (definition)]]"]
independent-of: [initialization, objective]
models: ["[[Committee machine]]"]
review: draft
---

In a [[Committee machine (definition)|committee machine]] with two hidden units ($K=2$), Gaussian inputs, and a teacher whose weights are drawn from a known prior, the Bayes-optimal learner exhibits a **specialization phase transition** at a critical sample complexity $\alpha_{\mathrm{spec}}$. Below $\alpha_{\mathrm{spec}}$, the learner cannot distinguish the two hidden units and learns a non-specialized solution where both student units estimate the same function. Above $\alpha_{\mathrm{spec}}$, the symmetry breaks: each student unit learns to predict one teacher unit, and the generalization error drops.

The transition is located under either of two priors on the weights, teacher and student alike, both computed in Figure 2 of the source. For Gaussian weights ([[Teacher committee machine on Gaussian inputs]]), the transition is continuous at a critical sample complexity near $2.04$. For binary (Rademacher) weights ([[Binary teacher and student weights in the committee machine]]), specialization is again continuous, near $1.58$, but at a slightly larger sample complexity, near $1.99$, the error reaches zero: the student learns the teacher exactly. This second transition is discontinuous, a first-order phase transition. Its information-theoretic location — computed from the global extremum of the replica free entropy rather than from the fixed point reached by approximate message passing — is near $1.54$, below the specialization transition at $1.58$: information-theoretically there is a single discontinuous transition towards perfect generalization, at $1.54$, so AMP's transitions at $1.58$ and $1.99$ do not reach the optimal performance.

```quote
In both left and right panels of Fig. 2 we observe the so-called specialization phase transition. Indeed, (13) has two types of fixed points: a non-specialized fixed point where every matrix element of the $K\times K$ order parameter $q$ is the same (so that both hidden neurons learn the same function) and a specialized fixed point where the diagonal elements of the order parameter are different from the non-diagonal ones. [...] For $\alpha>\alpha_{\rm spec}$, however, this symmetry gets broken as each of the hidden units correlates strongly with one of the hidden units of the teacher. [...] For Gaussian weights (Fig. 2 left), the specialization phase transition arises continuously at $\alpha^{G}_{\rm spec}(K=2)\simeq 2.04$. [...] We observe two phase transitions in the performance of AMP in this case: (a) the specialization phase transition at $\alpha_{\rm spec}^{B}(K=2)\simeq 1.58$, and for slightly larger sample complexity a transition towards perfect generalization (beyond which the generalization error is asymptotically zero) at $\alpha^{B}_{\rm perf}(K=2)\simeq 1.99$. [...] In doing so that we get that information theoretically there is a single discontinuous phase transition towards perfect generalization at $\alpha^{B}_{\rm IT}(K=2)\simeq 1.54$.
```

> [!notation]
> - $\alpha_{\mathrm{spec}}$ — the critical sample complexity at which the hidden units specialize.
> - $\alpha_{\mathrm{perf}}$ — the sample complexity above which the generalization error of the binary committee machine reaches zero.
> - $\alpha_{\mathrm{IT}}$ — the information-theoretic sample complexity at which perfect generalization becomes possible, computed from the global extremum of the replica free entropy.

## Derivation

The transition is located by the state evolution equations of the approximate message passing algorithm of [[aubin2019committee]], Algorithm 1, whose fixed points are the critical points of the replica free entropy (Theorem 3.1 of that paper). The two fixed points are the non-specialized one, where all entries of the order-parameter matrix are equal, and the specialized one, where the diagonal differs from the off-diagonal. The values near $2.04$, $1.58$ and $1.99$ are read off the state evolution curves in Figure 2 of the source; the information-theoretic value near $1.54$ comes from the global extremum of the replica free entropy, which the state evolution does not reach. The derivation is a replica calculation, not a proof: the theorem of [[aubin2019committee]] proves the formula for the free entropy but not the location of the transition.

## Remarks

- The transition exists only for a nonlinear activation: with a linear activation the model reduces to a single-layer network and no specialization occurs (Section 4.1 of the source).
- For $K=1$, which is a single-layer perceptron, there is no specialization transition at all.
- The paper notes that this gap between the information-theoretic performance and the performance of AMP — which is conjectured to be optimal among polynomial algorithms — had not been discussed before in the context of this model. The large-$K$ case makes this gap explicit; see [[Committee machine AMP computational gap]].