---
type: definition
kind: object
summary: The MNIST digit-classification tasks obtained by shuffling the input pixels by a fixed random permutation, one permutation per task.
axis: [data, target]
source: "[[kirkpatrick2017overcoming]]"
locator: "Section 2.1"
about: ["[[Catastrophic forgetting]]"]
review: draft
---

A **permuted MNIST** task is a task of the MNIST handwritten-digit classification problem in which the input pixels of all images are shuffled by one fixed random permutation before training. Each task is thus of equal difficulty to the original MNIST problem, though a different solution is required for each, and a sequence of tasks is a sequence of such permutations. The permutation is the same for every image of the task, so the tasks differ only in the arrangement of the input pixels, not in the labels. The target is the MNIST class label of each image, the same in every task: the permutations make the input domain very different but the output domain (i.e. the class labels) is shared.

```quote
We constructed the set of tasks from the problem of classifying hand written digits from the MNIST (LeCun et al., 1998) dataset, according to a scheme previously used in the continual learning literature (Srivastava et al., 2013; Goodfellow et al., 2014). For each task, we generated a fixed, random permutation by which the input pixels of all images would be shuffled. Each task was thus of equal difficulty to the original MNIST problem, though a different solution would be required for each. [...] This reflects the fact that the permutations make the input domain very different, but the output domain (i.e. the class labels) is shared.
```

## Remarks

- The scheme was used before this source in the continual learning literature (Srivastava et al., 2013; Goodfellow et al., 2014, as that source cites them), and the source says its own tasks follow it.
- [[zenke2017continual]] use the same benchmark with a different number of tasks, and [[aljundi2019gradient]] use ten permutations of the pixels of the MNIST images, with 1k training examples per task following GEM.
- Because the labels are the same in every task, the tasks share their output space; the source measures how much of the network each task then reuses by the overlap of their Fisher information matrices (Section 2.1 of [[kirkpatrick2017overcoming]]).
