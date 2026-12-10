---
type: model
summary: "A two-layer network with a fixed second layer, studied in statistical physics."
home: "[[Model systems]]"
prerequisites: ["[[Threshold network (definition)]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
explains: []
review: draft
---

> [!claim]
> The committee machine is a two-layer network whose second layer is fixed to unity, so that the output is the sign of a sum of threshold units; this leaves only the first-layer weights to learn, and its free entropy was proved to equal the replica formula under a technical assumption.

## Definition

![[Committee machine (definition)]]

The committee machine is a two-layer network with $K$ hidden units, each a threshold of one linear function of the input, and a second layer fixed to unity. The output is the sign of the sum of the $K$ hidden votes: the hidden units cast votes and the output is the majority. Because the second layer never changes, the only structure to learn is the $K$ first-layer weight vectors.

## Why theory uses it

The committee machine is, in the words of its source ([[aubin2019committee]]), "possibly the simplest version of a two-layers neural network" with all the second-layer weights fixed to unity, and the replica predictions for it have been put on a rigorous basis under hypotheses and one unproven technical assumption. By fixing the output layer to unity, the model has only the first-layer weights to learn; its replica formula was proved by the adaptive interpolation method (source, Sections 2 and 5). In the [[Teacher committee machine on Gaussian inputs|teacher-student setting]] — where a teacher committee machine generates the labels on Gaussian inputs and a student must learn them — the model exhibits specialization: at small sample size the student cannot tell the hidden units apart and learns a symmetric solution, while above a critical sample complexity the symmetry is broken and each hidden unit correlates strongly with one of the teacher's hidden units (source, Section 2). The model is also the first multi-layer neural network with a realistic nonlinearity (the sign function) for which such a large computational gap has been identified: in certain regimes the optimal generalization error is information-theoretically reachable but the best known polynomial-time algorithm, approximate message passing, fails to find it (the parity machine also shows such a gap but with a very peculiar nonlinearity).

## What it reproduces

- **Specialization phase transition.** Below a critical sample complexity $\alpha_{\mathrm{spec}}$ (measured in samples per input dimension), the student learns a non-specialized solution where the hidden units learn the same function; above $\alpha_{\mathrm{spec}}$ the symmetry breaks and each hidden unit correlates strongly with one teacher unit. For $K=2$ hidden units with Gaussian weights this transition is continuous at $\alpha_{\mathrm{spec}} \simeq 2.04$; with binary weights it is continuous at $\alpha_{\mathrm{spec}} \simeq 1.58$, followed by a discontinuous transition to perfect generalization at $\alpha_{\mathrm{perf}} \simeq 1.99$.

> [!notation]
> - $\alpha$ — the ratio of samples to input dimension, the sample complexity.
> - $\tilde{\alpha}$ — the sample complexity rescaled by the width, $\tilde{\alpha} = \alpha / K$.
> - $\alpha_{\mathrm{spec}}$ — the critical sample complexity at which the hidden units specialize.
> - $\alpha_{\mathrm{perf}}$ — the sample complexity above which the generalization error of the binary committee machine reaches zero.
> - $\varepsilon_{\mathrm{plateau}}$ — the generalization error at which approximate message passing gets stuck in the hard phase.
> - $q^\star$ — the overlap between the student estimate and the teacher weights, an order parameter of the replica formula.

- **Computational gap.** For large $K$ in the regime $\alpha = \Theta(K)$, the specialization transition becomes first order and creates a hard phase: below the first-order transition the optimal generalization error decreases towards a plateau $\varepsilon_{\mathrm{plateau}} \simeq 0.28$, and above it the error jumps discontinuously and then decays asymptotically as $1.25/\tilde{\alpha}$ (where $\tilde{\alpha} = \alpha/K$), but AMP cannot escape the non-specialized solution for $\alpha = o(K^2)$. Large computational gaps had been identified before in a range of inference problems, most famously planted clique; the committee machine is the first multi-layer neural network with realistic nonlinearities to exhibit such a large gap (the parity machine also presents such a gap, but with a very peculiar nonlinearity).

- **Bayes-optimal error.** The replica formula gives the exact Bayes-optimal generalization error as a function of the overlap $q^\star$ between the student estimate and the teacher weights, and the overlap itself is tracked by the state evolution of AMP. For $K=1$ the model reduces to a single-layer perceptron with no specialization transition; for linear activations the transition is absent as well, showing that the nonlinearity is essential. For the tree-like (non-overlapping) committee machine of [[monasson1996learning]] — a different architecture, where each hidden unit reads its own block of the input — the storage capacity is the value its source expects to equal the entropy-vanishing points it computes, $\alpha_{\mathrm{c}} = (16/\pi)\sqrt{\log K}$ ([[Committee machine capacity]]).

## What it leaves out

- **Multi-layer extensions.** The proof applies as long as only the first-layer weights are learned, in two-layer and multi-layer settings alike; learning the weights of later layers is left to future work.

- **Student-teacher width mismatch.** The analysis assumes the student has the same architecture as the teacher. The method applies when the student and teacher widths differ, but the proof does not extend easily to that case.

- **Large hidden width scaling.** The analysis takes $K = \Theta(1)$ as the input dimension $n \to \infty$. The open case is $\alpha = \Theta(1)$ with $K/n = \Theta(1)$ as $n \to \infty$, where both the number of hidden units and the number of samples grow with the input dimension; this scaling is challenging even for the non-rigorous replica method.

- **Algorithmic improvements.** The paper anticipates that studying the hard phase will, as elsewhere, boost the development of algorithms that match the predicted threshold; no algorithm that closes the gap is provided. The AMP algorithm itself requires $K$-dimensional integrals for $K > 2$, which slows it down; combining the large-$K$ expansion with AMP is suggested as a direction but not developed.