---
type: definition
kind: object
aliases: [Split-MNIST]
summary: The MNIST digit-classification tasks obtained by splitting the MNIST training set into subsets of consecutive digits, one task per subset.
axis: [data, target]
source: "[[zenke2017continual]]"
locator: "Section 5.1"
about: ["[[Catastrophic forgetting]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **split MNIST** task is a task of the MNIST handwritten-digit classification problem in which the full MNIST training data set is split into subsets of consecutive digits, each task consisting of the digits of one subset and distinguishing between them. The source's benchmark splits the data into five subsets of consecutive digits, the five tasks distinguishing two consecutive digits from 0 to 10, so that the tasks are disjoint in the labels they carry.

```quote
We first evaluated our algorithm on a split MNIST benchmark. For this benchmark we split the full MNIST training data set into 5 subsets of consecutive digits. The 5 tasks correspond to learning to distinguish between two consecutive digits from 0 to 10.
```

## Remarks

- The split is by consecutive digits: task $k$ holds the digits $2k$ and $2k+1$, and the source says its tasks correspond to distinguishing two consecutive digits from 0 to 10 (Section 5.1 of [[zenke2017continual]]).
- [[zenke2017continual]] use a multi-head readout on this benchmark, computing the loss only for the digits present in the current task, to avoid crosstalk between digits at the readout layer; the definition says what the tasks are, not how a model reads them out.
- The benchmark was used before this source in the continual learning literature, as this source cites it; this definition records the split the source states.
