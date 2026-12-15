---
type: result
summary: "Hypernetworks meta-learned on modular tasks reach high out-of-distribution accuracy on held-out combinations under compositional support and perform poorly when exactly one module is chosen per task; ANIL and MAML fail regardless"
rigor: empirical
provenance: published
source: "[[schug2024discovering]]"
locator: "Section 4.1, Figure 3B"
assumes: ["[[Modular task set with held-out combinations]]"]
unreported: [initialization, regime]
shows: ["[[Compositional generalization (definition)]]"]
models: []
architectures: []
review: draft
---

On the modular tasks of [[schug2024discovering]], where each task's network parameters are a sparse discrete combination of teacher modules and a fraction of the possible combinations is held out of training, linear and nonlinear hypernetwork students meta-learned with finite data per task reach high out-of-distribution accuracy on the held-out combinations under compositional training support — every held-out module occurs in some training combination — and drop below ANIL and MAML when the support is non-compositional. Monolithic architectures, ANIL and MAML, fail to generalize to the held-out combinations regardless of the support. Connected support is required as well: when exactly one module is chosen per task — $K=1$, so connected support is not satisfied — both hypernetworks perform poorly despite compositional support. The ground-truth task latent variables are linearly decodable from the student's embeddings with an $R^2$ score close to one in the compositional and connected case. The hypernetworks' advantage over the monolithic architectures carries to the compositional preference and goal grid worlds, where they generalize better to held-out combinations there too.

```quote
Figure 3B shows that both the nonlinear and linear hypernetwork achieve high OOD accuracy while ANIL and MAML fail to do so. When the training support is non-compositional the performance of the hypernetworks drops below that of ANIL and MAML. [...] In the case where exactly one module is chosen per task, $K=1$, the condition of connected support is not satisfied and as predicted by our theory, both the nonlinear and linear hypernetwork perform poorly in terms of compositional generalization despite the task support being compositional.
```

## Method

Empirical. [[schug2024discovering]] train teacher–student pairs of hypernetworks and of the monolithic architectures ANIL and MAML on tasks whose network parameters are sparse discrete combinations of $M$ teacher modules, holding out a fraction of the possible combinations, with a limited number of samples per task and meta-learning over tasks; the numbers are read from Figure 3 of the paper, whose caption states that the error bars in its panels B–F are the standard error of the mean over three seeds. The teacher–student setting of the theory is the one of Section 3.1 of the paper; the hyperteacher of Section 4.1, which is the experiment of this note, generalizes it to a teacher that modularly parameterizes multiple layers of a target network.

## Remarks

- The result is the empirical counterpart of [[A perfect student of a modular teacher identifies its modules and composes them]], which proves the statement in the infinite-data limit; the meta-learning experiment tests the same conditions with finite data.
- The learners overfit to the particular number of modules combined within a task: out-of-distribution accuracy decreases for a larger number of modules than what was encountered during training, and more gradient steps for task inference at evaluation only partially alleviate it (Section 4.1).
- The effect of overparameterization is sensitive: a certain overparameterization is necessary for the optimization to succeed, but performance decreases for larger overparameterization in both the hidden and the module dimension (Section 4.1, Figure 3F).