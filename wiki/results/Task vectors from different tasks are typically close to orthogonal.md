---
type: result
summary: Task vectors of CLIP models fine-tuned on different image classification tasks have small pairwise cosine similarities, the largest between semantically similar tasks; the source speculates this is why addition interferes little.
rigor: empirical
provenance: published
source: "[[ilharco2023editing]]"
locator: "Section 6, Figure 5"
assumes: ["[[Fine-tuning (definition)]]"]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task vector]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

Fine-tune a CLIP model on each of eight image classification tasks and measure the cosine similarity between the [[Task vector]]s of the tasks. The vectors are typically close to orthogonal, and the largest similarities occur between semantically similar tasks — MNIST, SVHN and GTSRB for digit recognition, EuroSAT and RESISC45 for satellite imagery. The source observes this and *speculates* that it is what lets addition combine task vectors with minimal interference; it does not prove the link.

```quote
We observe that vectors from different tasks are typically close to orthogonal, and speculate that this enables the combination of task vectors via addition with minimal interference.
We also observe higher cosine similarities when tasks are semantically similar to each other.
```

## Remarks

- The interference account of [[yadav2024ties]] measures sign conflicts between task vectors directly; the orthogonality here is observed, not proved to cause anything.
- The similarity is measured between task vectors of CLIP models fine-tuned on image classification tasks; the source reports no such measurement for its text models.