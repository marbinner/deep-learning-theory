---
type: conjecture
summary: Changes to a training procedure that raise its effective model complexity lower test error, except when that complexity is close to the number of training samples.
status: open
provenance: published
source: "[[nakkiran2021deep]]"
locator: "Hypothesis 1"
independent-of: [initialization, objective, algorithm, regime]
uses: ["[[Effective model complexity]]"]
shows: ["[[Double descent]]"]
review: draft
---

For any natural data distribution $\mathcal{D}$, any training procedure $\mathcal{T}$ based on neural networks, and small $\tau > 0$, consider predicting labels from $n$ samples of $\mathcal{D}$, and write $\mathrm{EMC}$ for the [[effective model complexity]] $\mathrm{EMC}_{\mathcal{D}, \tau}(\mathcal{T})$.

- **Underparameterized regime.** If $\mathrm{EMC}$ is sufficiently smaller than $n$, any perturbation of $\mathcal{T}$ that increases its effective complexity decreases the test error.
- **Overparameterized regime.** If $\mathrm{EMC}$ is sufficiently larger than $n$, any perturbation of $\mathcal{T}$ that increases its effective complexity decreases the test error.
- **Critically parameterized regime.** If $\mathrm{EMC} \approx n$, a perturbation of $\mathcal{T}$ that increases its effective complexity might decrease or increase the test error.

```quote
Hypothesis 1 (Generalized Double Descent hypothesis, informal) For any natural data distribution $\mathcal{D}$, neural-network-based training procedure $\mathcal{T}$, and small $\epsilon>0$, if we consider the task of predicting labels based on $n$ samples from $\mathcal{D}$ then:

Under-paremeterized regime.

If $\mathrm{EMC}_{\mathcal{D},\epsilon}(\mathcal{T})$ is sufficiently smaller than $n$, any perturbation of $\mathcal{T}$ that increases its effective complexity will decrease the test error.

Over-parameterized regime.

If $\mathrm{EMC}_{\mathcal{D},\epsilon}(\mathcal{T})$ is sufficiently larger than $n$, any perturbation of $\mathcal{T}$ that increases its effective complexity will decrease the test error.

Critically parameterized regime.

If $\mathrm{EMC}_{\mathcal{D},\epsilon}(\mathcal{T})\approx n$, then a perturbation of $\mathcal{T}$ that increases its effective complexity might decrease or increase the test error.
```

## Remarks

- The hypothesis is stated for any training procedure, which takes in the initialization, the objective and the algorithm, and it speaks of every relation between the effective complexity and the number of samples. It restricts the data to natural distributions and the model to neural networks, and defines neither term, so this page names no condition on the data, the target or the architecture.
- The authors call the statement a hypothesis and say that it is informal: "sufficiently smaller" and "sufficiently larger" have no formal specification, and the width of the critical interval depends on the distribution and the training procedure in ways they do not completely understand. The evidence they give for it is experimental.
