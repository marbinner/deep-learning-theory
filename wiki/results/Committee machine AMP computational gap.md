---
type: result
summary: In a large committee machine with Gaussian weights, the optimal error decays asymptotically as 1.25 divided by the rescaled sample complexity, but approximate message passing reaches it only above sample complexity of order K squared.
rigor: heuristic
provenance: published
source: "[[aubin2019committee]]"
locator: "Sections 4.2 and D, Figure 3"
assumes: ["[[Teacher committee machine on Gaussian inputs]]", "[[Isotropic Gaussian covariates]]", "[[Proportional asymptotics]]", "[[Committee machine (definition)]]"]
independent-of: [initialization, objective]
models: ["[[Committee machine]]"]
review: draft
---

In a [[Committee machine (definition)|committee machine]] with $K$ hidden units, Gaussian inputs, and Gaussian teacher and student weights, the **approximate message passing** (AMP) algorithm and the Bayes-optimal learner part ways in the large-$K$ limit. When the sample complexity $\alpha$ grows as $\Theta(K)$, the specialization transition becomes first order. For $\widetilde{\alpha} = \alpha/K$ below the first-order transition, near $7.65$, the optimal generalization error decreases towards a plateau near $0.28$; above it the error jumps discontinuously down and then decays asymptotically as $1.25$ divided by the rescaled sample complexity.

AMP's state evolution, however, remains at the non-specialized fixed point at least for $\alpha = o(K^2)$: the fixed point stays linearly stable there, so the state evolution cannot move to the specialized one. This creates a **computational-to-statistical gap**: the optimal generalization error is information-theoretically reachable with sample complexity $\alpha = \Theta(K)$, while AMP cannot go below the plateau $\varepsilon_{\mathrm{plateau}}$ there — and, per Appendix D of the source, AMP does not reach the optimum for any $\alpha < \Theta(K^2)$. The source identifies this as the first large computational gap in a model of a multi-layer neural network with realistic nonlinearities (the sign function); the parity machine also presents such a gap, but with a very peculiar nonlinearity.

```quote
The specialization transition arises for $\alpha=\Theta(K)$, so we define $\widetilde{\alpha}\equiv\alpha/K$. The specialization is now a 1st order phase transition, meaning that the specialization fixed point first appears at $\widetilde{\alpha}^{G}_{\rm spinodal}\simeq 7.17$ but the free entropy global extremizer remains the one of the non-specialized fixed point until $\widetilde{\alpha}^{G}_{\rm spec}\simeq 7.65$. This has interesting implications for the optimal generalization error that gets towards a plateau of value $\varepsilon_{\rm plateau}\simeq 0.28$ for $\widetilde{\alpha}<\widetilde{\alpha}^{G}_{\rm spec}$ and then jumps discontinuously down to reach a decay asymptotically as $1.25/\widetilde{\alpha}$. [...] AMP is conjectured to be optimal among all polynomial algorithms (in the considered limit) and thus analyzing its state evolution sheds light on possible computational-to-statistical gaps that come hand in hand with 1st order phase transitions. In the regime of $\alpha=\Theta(K)$ for large $K$ the non-specialized fixed point is always stable implying that AMP will not be able to give a lower generalization error than $\varepsilon_{\rm plateau}$. Analyzing the replica formula for large $K$ in more details, see sec. D, we concluded that AMP will not reach the optimal generalization for any $\alpha<\Theta(K^{2})$.
```

> [!notation]
> - $\alpha$ — the sample complexity: the number of training examples per input dimension.
> - $\widetilde{\alpha}$ — the sample complexity rescaled by the width, $\widetilde{\alpha} = \alpha / K$.
> - $\varepsilon_{\mathrm{plateau}}$ — the generalization error at which AMP gets stuck in the hard phase.

## Derivation

The result comes from the large-$K$ expansion of the replica free entropy (Section 4.2 of the source), with the overlaps scaled by the width. The generalization error is computed in closed form from the overlaps. The stability of the non-specialized fixed point under the state evolution of AMP is analyzed in Appendix D of the source: the fixed point remains linearly stable at least for $\alpha = o(K^2)$, so AMP cannot escape it in that regime; the case $\alpha = \Theta(K^2)$, where a term of the expansion could make the fixed point unstable, is left open by the source. The conjecture that AMP is optimal among all polynomial algorithms is the standard conjecture for this class of models; the gap is therefore between the information-theoretic optimum and the best known polynomial algorithm, not a proved lower bound for all algorithms.

## Remarks

- The gap is a conjecture about polynomial algorithms, not a theorem: AMP is conjectured to be optimal, and the source says so. A proof that no polynomial algorithm can close the gap would require a lower bound against all polynomial-time algorithms, which the source does not provide.
- The analysis takes $K = \Theta(1)$ with $n \to \infty$, so $K/n \to 0$. The open case the source names is $\alpha = \Theta(1)$ with $K/n = \Theta(1)$ as $n \to \infty$ (Section 6), where both the width and the sample count grow with the input dimension.
- [[Committee machine specialization transition]] describes the $K=2$ case, where the transition is continuous for Gaussian weights and the gap between AMP and the information-theoretic optimum is small.