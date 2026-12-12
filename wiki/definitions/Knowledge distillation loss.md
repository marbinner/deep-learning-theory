---
type: definition
kind: object
family: loss
summary: The loss that trains a student classifier on the temperature-softened output distribution of a teacher classifier, the cross-entropy against the teacher's soft targets on a transfer set.
axis: objective
source: "[[hinton2014distilling]]"
locator: "Section 2"
task: classification
proper-scoring-rule:
review: draft
---

The **knowledge distillation loss** trains a *student* classifier to match the *teacher* classifier's output distribution rather than the hard labels of a training set. Write $v(x) \in \mathbb{R}^C$ for the logits of the teacher at an input $x$ and $z(x) \in \mathbb{R}^C$ for those of the student, where $C$ is the number of classes. At a temperature $T > 0$ the teacher gives the softened distribution

$$r_i(x) = \frac{\exp(v_i(x)/T)}{\sum_{j=1}^{C} \exp(v_j(x)/T)} ,$$

and the student gives $q_i(x)$ with $z$ in place of $v$. On a *transfer set* of $n$ inputs, the loss is the [[Cross-entropy loss]] of the student's softened distribution against the teacher's soft targets,

$$\mathcal{L}(\theta) = -\frac{1}{n} \sum_{k=1}^{n} \sum_{i=1}^{C} r_i(x_k) \log q_i(x_k; \theta) ,$$

where $\theta$ are the student's parameters; the averaging over the transfer set is this note's writing of the source's prose, which says the cross-entropy is "computed using the same high temperature" without writing a formula. The transfer set may be the teacher's training set or another set of inputs. Where the hard labels of the transfer set are known, the source trains on a weighted average of this loss and the cross-entropy of the same student logits at temperature $1$ against the correct labels, with a lower weight on the hard-label term; because the gradients of the soft-target term scale as $T^{-2}$, the source multiplies them by $T^2$ so that the balance of the two terms stays roughly unchanged when $T$ changes. The whole procedure, in which this loss is the objective of the student, is [[Knowledge distillation (definition)|knowledge distillation]].

```quote
In the simplest form of distillation, knowledge is transferred to the distilled model by training it on a transfer set and using a soft target distribution for each case in the transfer set that is produced by using the cumbersome model with a high temperature in its softmax. [...] The first objective function is the cross entropy with the soft targets and this cross entropy is computed using the same high temperature in the softmax of the distilled model as was used for generating the soft targets from the cumbersome model. The second objective function is the cross entropy with the correct labels. This is computed using exactly the same logits in softmax of the distilled model but at a temperature of 1.
```

> [!notation]
> - $C$ — the number of classes.
> - $T$ — the temperature of the softmax, a positive number that is usually one.
> - $v_i$ — the logit that the teacher gives to class $i$.
> - $z_i$ — the logit that the student gives to class $i$.
> - $r_i$ — the probability that the teacher's softened distribution gives to class $i$.
> - $q_i$ — the probability that the student's softened distribution gives to class $i$.

## Remarks

- The source calls the teacher the *cumbersome model* and the student the *distilled model*; it writes the teacher's logits as `v_i`, the student's as `z_i`, the teacher's softened probabilities as `p_i` and the student's as `q_i`. The wiki's $p$ is the number of trainable parameters, so the teacher's probabilities are written $r_i$ here, as in [[Knowledge distillation (definition)]].
- The source writes no formula for the loss, and says nothing about averaging it over the transfer set; this note writes the average, in the same notation as [[Knowledge distillation (definition)]], which is the same objective on the same transfer set. The two notes declare each symbol of the loss in the same words, because a note inherits only the symbols of the notes it builds on, and an article that shows both would otherwise see each letter twice.
- The source computes the soft-target cross-entropy with the same high temperature $T$ in the student's softmax as was used to generate the soft targets, and the hard-label cross-entropy with the same logits at temperature $1$ (Section 2).
- At a high temperature, with the logits zero-meaned for each transfer case, the gradient of this loss is approximately proportional to the difference of the student's and the teacher's logits, so distillation is approximately the same as minimizing $\frac{1}{2}(z_i - v_i)^2$ (Section 2.1, Equation 4). This equivalence is a limit, not the loss itself.
- The source's experiments set the temperature by hand: $T = 20$ on MNIST with a small student, and intermediate temperatures for a student much too small to capture all of the teacher's knowledge; these settings are not part of the definition.
- The family property `proper-scoring-rule` is left empty: the source says nothing about whether the expectation of this loss is smallest at some true distribution. The source states the loss against the teacher's softened outputs, not against a distribution over the labels, and the property as the catalogue states it concerns the true distribution of the data.
