---
type: result
rigor: proved
kind: theorem
assumes: ["[[Repeated observations of coordinate inputs]]", "[[Balanced pairs of neurons on coordinate axes]]", "[[Binary labels in plus or minus one]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Fixed finite width]]", "[[Training set drawn independently from the data distribution]]"]
quantity: ["[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[The first growing neuron selects an extreme label average on coordinate inputs]]", "[[Change in population loss from a neuron at fixed weights]]"]
architectures: ["[[Multilayer perceptron]]"]
summary: For a noise law versus an unknown deterministic labeling, each repeat halves the exact optimal error in predicting whether the first growing neuron helps.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use the [[The first growing neuron selects an extreme label average on coordinate inputs|coordinate crossing model]] for either activation, including its start and derivative conventions. Write $e_j$ for the standard coordinate vector. Take $0<c\le1$ with $A\varepsilon^{q+1}<c/2$. Draw the $n$ training inputs independently and uniformly from the $d$ coordinate vectors. Decide from the sample and initial weights whether a first crossing occurs with strictly positive [[Change in population loss from a neuron at fixed weights|population gain]]. Count absence as a negative outcome.

Compare two label laws. Under the first, every visit has a fresh independent fair label. Under the second, an arbitrary fixed vector $\tau\in\{-1,1\}^d$ assigns label $\tau_j$ to every occurrence of $e_j$, including at test time. Let $P_0$ and $P_\tau$ denote these laws. For a decision rule $T$, possibly randomized, define its error by

$$E(T)=\tfrac12 P_0(T=1)+\tfrac12\sup_\tau P_\tau(T=0),$$

where one means that the rule predicts a helpful crossing. Write $\rho$ for the number of distinct training inputs. Then

$$\inf_T E(T)=\tfrac12\mathbb E[2^{\rho-n}].$$

Conditional on any fixed input list the same minimax error is $2^{\rho-n}/2$. In particular it is one half for a list without repeats, even if the decision rule can simulate the entire training trajectory.

> [!notation]
> - $\tau$, $P_0$, $P_\tau$ — deterministic labeling, fair-label law and deterministic-label law.
> - $T$, $E(T)$ — binary decision rule and its equally weighted error against the worst deterministic alternative.
> - $\rho$ — number of distinct input vectors observed.

## Proof

**The loss question is a testing question.** Under fair labels the true label means are zero. At every possible crossing the population gain is $c(D-c/2)/d<0$. Under a fixed deterministic labeling all visited coordinates have absolute empirical mean one, strictly above $c-D$ since $D>0$. A first crossing occurs, its sign agrees with the true label and the gain is $c(1+D-c/2)/d>0$. These conclusions use the coordinate calculation, which allows unequal counts.

**Identical observations on a common event.** Call labels consistent if all visits to each input have the same label. Conditional on the inputs, exactly $2^{\rho}$ of the $2^n$ fair label sequences are consistent. Under a uniform mixture over all deterministic labelings the same consistent sequences are equiprobable and no other sequence is possible.

Let $r$ be the probability of predicting helpful under that mixture conditional on the inputs. The conditional fair-label probability of predicting helpful is at least $2^{\rho-n} r$, because conditional on consistency the data laws coincide. The mixture probability of predicting otherwise is $1-r$. Their half sum is at least $2^{\rho-n}/2$. Average over inputs and use that the worst deterministic error is at least the mixture error. The same proof works for a fixed list. Extra computations or independent randomization preserve equality of the conditional observation laws.

**Attainment.** Predict helpful exactly on consistent data. This makes no error under any deterministic labeling and incurs exactly the consistency probability under the fair law. It attains both bounds. ∎

> [!notation]
> - $r$ — conditional probability of predicting helpful under the mixture of deterministic alternatives.

## Remarks

A union bound on colliding pairs gives an unconditional lower bound $(1-n(n-1)/(2d))/2$ on the error. The exact result concerns the specified alternatives and loss at a crossing. It does not say that repeats are necessary when relations between the labels of distinct inputs are known.
