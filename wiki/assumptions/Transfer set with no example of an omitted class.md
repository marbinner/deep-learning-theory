---
type: assumption
summary: One class of the classifier's label set is omitted entirely from the transfer set, so the student never sees an input of that class during distillation.
axis: data
source: "[[hinton2014distilling]]"
locator: "Section 3"
review: draft
---

The label set of the classifier has an *omitted class*, and the transfer set contains no input of it: every example of that class that the original data had is left out, and the remaining examples of the other classes form the transfer set. The teacher was trained on the original data, with examples of the omitted class, and the student never sees one. The student's output over the omitted class comes only from the teacher's distribution on the remaining classes.

```quote
We then tried omitting all examples of the digit 3 from the transfer set. So from the perspective of the distilled model, 3 is a mythical digit that it has never seen.
```

## Remarks

- The condition is a property of the transfer set, not of the task: the test set still contains examples of the omitted class, and the question it makes is whether the student can classify them.
- The source states the condition only in its MNIST experiment, where the omitted class is the digit 3; the condition as stated here is the wiki's general reading of that experiment.
- The condition does not say how few examples a class must have to count as omitted: a transfer set with a handful of examples of a class meets it, and so does one where the class occurs in name but not in fact. The source's experiment omits the class entirely.
- A transfer set that omits a class is not the same as a class imbalance among the classes it does contain: the assumption of [[Two groups of classes with different sample counts]] keeps every class present.