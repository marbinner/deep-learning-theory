---
type: assumption
summary: "A representation is trained sequentially with the supervised contrastive loss, and a nearest-mean-of-exemplars classifier is built from a few examples per class at evaluation."
axis: algorithm
source: "[[davari2022probing]]"
locator: "Sections 3.4 and 4.3"
review: draft
---

The representation is trained sequentially on each task with the supervised contrastive loss, and after training a nearest-mean-of-exemplars classifier is built from $M = 5$ randomly chosen examples per class of a task; the examples are used at evaluation to construct class means and are not replayed during training.

```quote
We thus evaluate the use of the NME in combination with SupCon. As discussed in Sec 3.4 such an approach allows a simpler alternative to ER methods and moreover facilitates fast remembering not relying on a buffer and repeatedly training the model with old samples. We use the SplitCIFAR100 dataset to compare against several CL specific methods such as LwF and ER in Tab. 6. We use a memory with $M=5$ samples per class for this. We chose the exemplars at random to simulate re-encountering an old task.
```

> [!notation]
> - $M$ — the number of examples per class used to construct the nearest-mean-of-exemplars classifier.

## Remarks

The source describes the nearest-mean-of-exemplars procedure in Section 3.4: class means are computed from a small set of examples at the end of the sequence or upon re-encountering an old task, rather than using the exemplars for rehearsal during training.
