---
type: concept
summary: "Tasks whose networks are sparse combinations of shared modules, with combinations held out; the testbed for in-context compositional generalization."
home: "[[Generalization]]"
prerequisites: ["[[Compositional generalization]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A modular task set is a set of regression tasks whose network parameters are sparse combinations of shared modules, with some module combinations held out of training; fitting the training combinations and composing the held-out ones separates composition from memorization.

**Modular task sets** are the setting in which [[kobayashi2024when]] and [[schug2024discovering]] measure compositional generalization: each task's network is a one-hidden-layer MLP whose hidden-layer weights are a sparse linear combination of fixed module matrices, and the combinations of modules that training tasks use are a chosen subset of all combinations. Because the number of possible tasks grows exponentially in the number of modules and the held-out combinations are evaluated on held-out data, generalization to them is what the setting measures: a model that has only fit the training combinations must compose the held-out ones from the modules it was shown. The setting matters because it makes the question of [[Combining rules in context]] precise: a task is a combination of rules, and the held-out combinations are the novel ones.

## Intuition

Each module is a full set of task-network parameters, and a task's parameters are a weighted sum of the modules its mask allows. Because the number of combinations grows exponentially in the number of modules, holding out a subset of combinations leaves a model that has only memorized the training tasks unable to learn the held-out ones from demonstration. The task code that selects the modules can be decoded from the model's residual stream by a linear regressor trained on in-distribution sequences ([[kobayashi2024when]], Appendix C.2), and the paper reads the combination of this decodability with the failure on the held-out tasks as task inference that generalizes compositionally but an inability to leverage the inferred code to predict the correct label there — inference without execution, in the distinction this page draws between the two halves of composition, so that a model that composes the modules would have to succeed at both. The definition of the task set is [[Modular task set (definition)]], and the condition that fixes the data and the target is [[Modular task set with held-out combinations]].

## The smallest model that shows it

The smallest instance is the one [[kobayashi2024when]] use: six modules, an input dimension of $16$, and a teacher network with a GELU hidden layer of width $16$ and a single output unit, with the training masks of the source's Table 1 and the held-out evaluation on the 2-hot masks unseen in training.

## Formal statement

The exact statement of when a perfect student of a modular teacher composes is [[A perfect student of a modular teacher identifies its modules and composes them]]: in the infinite-data limit, a linear hypernetwork student whose modules are an invertible linear transformation of the teacher's composes every module combination, provided the training support is compositional and connected. The empirical counterpart on transformers is [[A hypernetwork bottleneck lets a transformer compose held-out module combinations]].

## Evidence and limits

- [[A vanilla transformer infers the task latent but fails to compose held-out module combinations]]: the failure mode the setting is built to expose.
- [[A hypernetwork bottleneck lets a transformer compose held-out module combinations]] and [[A hypernetwork meta-learned on modular tasks composes held-out combinations exactly under connected support]]: the architectural remedy, with and without a transformer.
- The setting is one synthetic task family at a small scale: six modules, an input dimension of sixteen, and numbers read from figures of the papers. The theory of [[schug2024discovering]] is stated in the infinite-data limit for matched linear hypernetworks, and its authors say that whether gradient-based learning reaches the modular solution, and what overparameterization does, is less clear.

## Relation to other ideas

- [[Compositional generalization]] is the general capability; the modular task set is the setting in which it is measured exactly for tasks that are combinations of rules.
- [[In-context learning]] is the paradigm the transformers of [[kobayashi2024when]] work in: the tasks are presented as prompts, with no parameter updates.
- [[Task arithmetic and model merging]] is the related practice of combining task vectors after training; the modular task set asks whether a model can combine rules at inference time instead.