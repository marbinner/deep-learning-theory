---
type: definition
kind: object
family: benchmark
summary: "A benchmark of six sequence tasks with inputs from 1K to 16K tokens, introduced to compare efficient Transformer models under long-context scenarios."
source: "[[tay2020long]]"
locator: "Abstract; Section 2.2"
measures: "How well a sequence model handles long inputs: the paper presents the suite as a systematic and unified test of model quality under long-context scenarios, with tasks chosen to probe hierarchical structure, byte-level composition, document similarity, spatial relations and path finding."
domain: [language, vision, mathematics, reasoning, long-context]
metric: "Accuracy on each task; the LRA score is the unweighted average of the five task accuracies other than Path-X, which is left out of the average."
items: 6
review: draft
---

**Long Range Arena** (LRA) is a benchmark of six sequence tasks whose inputs range from 1K to 16K tokens, introduced to compare sequence models under long-context scenarios in one setup ([[tay2020long]], Abstract and Section 2). The tasks are Long ListOps, a ten-way classification of hierarchically structured sequences of up to 2K tokens; byte-level text classification of IMDb reviews at a fixed length of 4K; byte-level document retrieval on the ACL Anthology Network, which decides from two documents of 4K tokens each whether two papers have a citation link; image classification on gray-scale CIFAR-10 flattened to a sequence of 1,024 pixels; Pathfinder, a binary decision whether two points in a 32 × 32 image are joined by a path of dashes; and Path-X, the same task at 128 × 128, or 16,384 pixels (Section 2.2). The paper designs the benchmark to be model agnostic and puts pretraining out of scope, and it excludes data augmentation (Section 1 and Section 2.1). The score on each task is accuracy, and the LRA score is the unweighted average of the five task accuracies other than Path-X, which stays in the suite but is left out of the average, since no model learns it and it has no impact on relative performance (Table 1). The paper compares the vanilla Transformer, a local-attention baseline and a set of efficient Transformer models on the suite, and reports that no one of them is best on every task (Sections 3.1, 3.3 and 3.5).

```quote
This paper proposes a systematic and unified benchmark, Long-Range Arena , specifically focused on evaluating model quality under long-context scenarios. Our benchmark is a suite of tasks consisting of sequences ranging from $1K$ to $16K$ tokens, encompassing a wide range of data types and modalities such as text, natural, synthetic images, and mathematical expressions requiring similarity, structural, and visual-spatial reasoning.
```

## Remarks

- The paper calls the benchmark both Long-Range Arena and Long Range Arena; the title of the paper writes the latter, and this entry uses the title's spelling.
- The six tasks are grouped as five in the reported average: Path-X is a longer version of Pathfinder and is not included in the average (Table 1).
- The paper puts pretraining out of scope and avoids data augmentation, and its introduction gives decoupling the inductive bias from pretraining as a reason (Section 1 and Section 2.1).
