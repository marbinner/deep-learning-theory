---
type: definition
kind: procedure
axis: objective
summary: A training procedure in which a student classifier is fitted to the temperature-softened output distribution of a teacher classifier instead of, or in addition to, the hard labels.
source: "[[hinton2014distilling]]"
locator: "Section 2"
review: draft
---

**Knowledge distillation** trains a *student* classifier on the outputs of a *teacher* classifier. Write $v(x) \in \mathbb{R}^C$ for the logits of the teacher at an input $x$ and $z(x) \in \mathbb{R}^C$ for those of the student, where $C$ is the number of classes. At a temperature $T > 0$ the teacher gives the softened distribution

$$r_i(x) = \frac{\exp(v_i(x)/T)}{\sum_{j=1}^{C} \exp(v_j(x)/T)} ,$$

and the student gives $q_i(x)$ with $z$ in place of $v$. The student minimizes the [[cross-entropy loss]] against these *soft targets* over a *transfer set* of $n$ inputs,

$$\mathcal{L}(\theta) = -\frac{1}{n} \sum_{k=1}^{n} \sum_{i=1}^{C} r_i(x_k) \log q_i(x_k; \theta) ,$$

where $\theta$ are its parameters. The transfer set may be the teacher's training set or another set of inputs. When the hard labels of the transfer set are known, a second cross-entropy against them is usually added to $\mathcal{L}$ with a weight.

```quote
Neural networks typically produce class probabilities by using a “softmax” output layer that converts the logit, $z_{i}$, computed for each class into a probability, $q_{i}$, by comparing $z_{i}$ with the other logits. [...] where $T$ is a temperature that is normally set to $1$. Using a higher value for $T$ produces a softer probability distribution over classes. In the simplest form of distillation, knowledge is transferred to the distilled model by training it on a transfer set and using a soft target distribution for each case in the transfer set that is produced by using the cumbersome model with a high temperature in its softmax.
```

> [!notation]
> - $C$ — the number of classes.
> - $T$ — the temperature of the softmax, a positive number that is usually one.
> - $v_i$ — the logit that the teacher gives to class $i$.
> - $z_i$ — the logit that the student gives to class $i$.
> - $r_i$ — the probability that the teacher's softened distribution gives to class $i$.
> - $q_i$ — the probability that the student's softened distribution gives to class $i$.

## Remarks

- The source calls the teacher the *cumbersome model* and writes its logits as `v_i`, the student's as `z_i`, the teacher's softened probabilities as `p_i` and the student's as `q_i`; the wiki's $p$ is the number of trainable parameters, so the teacher's probabilities are written $r_i$ here.
- A temperature of one leaves the distributions unchanged, and as $T \to \infty$ the teacher's distribution approaches the uniform one.
- The hard labels are recovered as the limit $T \to 0$ of the teacher's distribution when the teacher is a classifier that predicts one class with probability one.
