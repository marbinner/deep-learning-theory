---
type: assumption
summary: A control behaviour assigns each of 45 part-of-speech tags to each word type, sampled independently for every type from the empirical token distribution of the tags.
axis: target
source: "[[hewitt2019designing]]"
locator: "Section 2.1"
review: draft
---

A [[Control task|control task]] for English part-of-speech tagging is built by the construction of [[Control task]] with a particular choice of the control behaviour $C(v)$. Every word type $v$ of the vocabulary is given, independently at random, one of the $45$ part-of-speech tags as its control behaviour, sampled from the empirical token distribution of the tags in the corpus; every token of the type then carries that tag, whatever its context. The tag distribution of the control task therefore matches the marginal distribution of the part-of-speech task, and the output of the control task is a deterministic function of the word type alone, so a probe can do well on it only by memorizing which type was given which tag.

```quote
In part-of-speech tagging, the set $\mathcal{Y}$ is the tagset, $1:45$ (corresponding to NN, NNS, VB,…). To construct a control task, we independently sample a control behavior $C(v)$ for each $v\in V$. [...] For part-of-speech tagging, each control behavior directly specifies the output $y_{i}$ for $x_{i}$ as an integer from $1:45$, so we sample from 45 behaviors22
```

## Remarks

The assumption names the part of the setup on which the part-of-speech [[A linear probe is selective on ELMo part-of-speech tagging]] result is observed: how the labels of the control task arise. The footnote of the source says that the exact distribution from which the behaviour is sampled is not crucial, and that it samples from the empirical token distribution so that the marginal probability of each label is similar to that of the linguistic task; the note states the choice the experiments used.

This is one control behaviour among those a control task can take: [[Control task]] fixes the construction, and the same construction with the three attachment behaviours of Section 2.2 gives the control task for dependency edge prediction.
