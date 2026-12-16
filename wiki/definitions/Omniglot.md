---
type: definition
kind: object
family: dataset
summary: "A dataset of characters for few-shot classification (1-shot and 5-shot): 1623 characters from 50 alphabets, each drawn 20 times by different people."
axis: [data, target]
source: "[[finn2017model]]"
locator: "Section 5.2"
modality: [image]
task: "Classification of a character into one of the character classes, from 1 or 5 examples of each"
examples: 32460
classes: 1623
synthetic: no
review: draft
---

**Omniglot** is a dataset of characters for few-shot classification (1-shot and 5-shot): $1623$ characters from $50$ alphabets, each drawn $20$ times by different people.

```quote
The Omniglot dataset consists of 20 instances of 1623 characters from 50 different alphabets. Each instance was drawn by a different person.
```

## Remarks

- The source of this entry, the MAML paper, describes the dataset in the passage above and gives its N-way 1-shot and 5-shot task: select N unseen classes, provide K instances of each and classify new instances within the N classes (Section 5.2). The 20 instances of each of the 1623 characters give 32460 examples.
- The source trains on tasks drawn from $1200$ of the characters, irrespective of alphabet, with rotations by multiples of $90$ degrees, and evaluates on the remaining characters (Section 5.2).
- The source reports the size of the images its own models receive, $28 \times 28$; it gives no size for the drawings themselves.
