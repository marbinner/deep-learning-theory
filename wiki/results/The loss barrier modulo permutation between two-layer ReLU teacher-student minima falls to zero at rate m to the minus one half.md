---
type: result
summary: For a two-layer ReLU student fitting a two-layer ReLU teacher under a uniform-distribution assumption on the solutions, the loss barrier between two minima after a permutation falls to zero at rate O(m to the minus one half).
rigor: proved
kind: theorem
provenance: published
source: "[[zhan2025analyzing]]"
locator: "Theorem 6"
assumes: ["[[Inputs uniform on the sphere]]", "[[Realizable target of a two-layer ReLU network]]", "[[Squared loss]]", "[[Two-layer ReLU network with an unnormalized readout]]"]
independent-of: [initialization, algorithm]
supports: ["[[Most SGD solutions are linearly mode connected modulo permutation]]"]
shows: ["[[Linear mode connectivity modulo permutation]]"]
quantity: ["[[Loss barrier along a linear path]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Permutation symmetry and model merging]]"]
review: draft
---

Take a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network]] of width $m$ trained on a [[Realizable target of a two-layer ReLU network|two-layer ReLU teacher]] whose weight vectors are orthonormal, with inputs drawn as in [[Inputs uniform on the sphere]] and the [[Squared loss|squared loss]]. Suppose the solutions follow the uniform-distribution assumption of the source (Assumption 3): each neuron is equally likely to take each of the teacher-width-plus-one types of the global minima manifold, the nonzero entries of a neuron of a given type are uniform on the simplex, and no neuron is zero. Let $\theta_1, \theta_2$ be two such global minima, and let $\varpi$ be the permutation that the source's Algorithm 1 chooses, which sorts the nonzero entries of each column in descending order and matches the neurons of the same type. Then the [[Loss barrier along a linear path|loss barrier]] between $\theta_1$ and the permuted second minimum $\varpi(\theta_2)$ tends to zero as the width $m$ grows, at rate

$$\mathrm{Bar}(\theta_1, \varpi(\theta_2)) = O\bigl(m^{-1/2}\bigr) \qquad (m \to \infty),$$

independent of the input dimension $d$ in its exponent: the proved bound is $O(1-\gamma)=O(m^{-1/2})$, whose constant carries the teacher width $M$ and the matched fraction $\gamma$, and no $d$. The rate is proved under a further approximation, that for each type the matched fraction of the nonzero entries is the same constant in both solutions.

```quote
For any two solutions $W^{(1)},W^{(2)}$ following the Assumption 3, denote $\widetilde{W}^{(2)}$ as the permuted solution obtained by the Algorithm 1. [...] Then we have $B(W^{(1)},W^{(2)})\to 0$ when $m\to\infty$, and the decay rate is $B(W^{(1)},W^{(2)})=O(m^{-1/2})\ (m\to\infty)$.
```

> [!notation]
> - $\varpi$ — a permutation symmetry of the network; here the one that Algorithm 1 of the source chooses.
> - $\mathrm{Bar}$ — the [[Loss barrier along a linear path|loss barrier]] between two parameter vectors.
> - $M$ — the width of the teacher network; the source writes it `M`.
> - $\gamma$ — the matched fraction of the nonzero entries of each type, the same constant in both solutions; the source writes it `\gamma`.

## Proof

The source proves it in Appendix A.2. Under the uniform-distribution assumption the type vector of each minimum is multinomial, and the nonzero entries of each type are uniform on the simplex; the barrier is written as a sum over the neurons the permutation matched and the neurons it left over. The matched part cancels against the endpoint terms up to constants in $\gamma$, and the leftover neurons — whose weights carry two nonzero entries each, and whose total weight is of order $1-\gamma$ — contribute the $(1-\gamma)$ and $(1-\gamma)^2$ terms, whose combination is $O(1-\gamma)=O(m^{-1/2})$. The rate is proved under the approximation of the source's equation 10, that for each type $j$ and each solution $k$ the sum of the nonzero entries of the neurons matched to that type is $\gamma$, the same constant in both solutions.

## Remarks

- The source writes the width as `m`, the teacher width as `M`, the two minima as `W^{(1)}, W^{(2)}`, the permuted second minimum as `\widetilde{W}^{(2)}`, the permutation as Algorithm 1, the loss as `L` and the barrier as `B`; this note writes $m$, $\theta_1$, $\theta_2$, $\varpi(\theta_2)$, $\varpi$ and $\mathrm{Bar}$, because `\theta` and `L` already have one meaning in the wiki.
- The result is a special case of [[Most SGD solutions are linearly mode connected modulo permutation]]: it proves, in one architecture, target and data, that the barrier after a permutation falls to zero, but under an assumption about the distribution of the solutions themselves (Assumption 3) rather than a property of SGD, and for global minima rather than for the solutions SGD reaches. The source attempts to validate Assumption 3 by simulation (Appendix B.2, Figure 9) and notes that the distribution pattern "is not stable enough with the changes in learning rate, $m,M$, and $d$"; the assumption is not derived from the training dynamics.
- The barrier is between two points that both lie on the global minima manifold; the source does not prove the barrier between two trained networks that are not global minima.
- The exponent of the rate $O(m^{-1/2})$ has no input dimension $d$, unlike the $\tilde{O}(m^{-1/(2d+4)})$ upper bound of [[Wide one-hidden-layer ReLU networks are linearly mode connected at initialization modulo permutation]] — the comparison the source itself makes in its Introduction, against the curse of dimensionality; the constant of the proved bound carries the teacher width $M$ and the matched fraction $\gamma$ (Appendix A.2), and the source's simulation shows the barrier moving with $d$ at fixed $m$ and $M$ (Figure 11). The two results are proved for different settings in any case: trained global minima of a teacher-student model, not random initialization.
- The source also locates, by simulation, the peak of the barrier when the student width is twice the teacher width, and a double descent in which the first descent appears in the under-realization regime as $m$ approaches $M$ and the second once $m$ exceeds $2M$ (Figures 2-4), and an experiment on MNIST with four-layer MLPs showing the same peak (Section 6); those are measurements, not the theorem.