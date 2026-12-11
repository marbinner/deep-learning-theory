---
type: conjecture
summary: "Analogous features and circuits form across models and tasks, so that the same kinds of features and circuits recur in networks trained differently."
status: open
provenance: published
source: "[[olahzoom]]"
locator: "Claim 3: Universality"
assumes: []
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: []
models: []
architectures: []
about: ["[[Universality in interpretability]]"]
review: draft
---

**Analogous features and circuits form across models and tasks.** When different networks are trained, the same kinds of features — directions in activation space that represent properties of the input — arise in them, and those features are connected by the weights into the same kinds of circuits. The claim is about analogy: the source says that analogous features and circuits form, not that every network has an identical feature for every concept.

```quote
Analogous features and circuits form across models and tasks. It’s a widely accepted fact that the first layer of vision models trained on natural images will learn Gabor filters. Once you accept that there are meaningful features in later layers, would it really be surprising for the same features to also form in layers beyond the first one?
```

## Remarks

- The source states the claim as one of three deliberately speculative claims about neural networks, and calls its own evidence for this one anecdotal: a few low-level vision features, such as curve detectors and high-low frequency detectors, seem to form across AlexNet, InceptionV1, InceptionV3 and residual networks, and in models trained on Places365 instead of ImageNet ([[olahzoom|Olah et al. 2020]], Section "Claim 3: Universality").
- The claim is close to [[strong universality of a mechanism]] but weaker: it says analogous features, and the source's glossary defines a universal feature as one that reliably forms across different models and tasks ([[olahzoom|Olah et al. 2020]], Glossary).
- [[chughtai2023toy]] finds evidence for [[weak universality of a mechanism]] and against the strong form in group-composition networks, and [[gurnee2024universal]] finds that only 1 to 5 percent of GPT-2 neurons are universal across seeds. The conjecture itself is not settled by either: it does not say how many features recur.