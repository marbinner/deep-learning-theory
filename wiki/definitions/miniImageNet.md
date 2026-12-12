---
type: definition
kind: object
family: dataset
summary: "A 100-class subset of ImageNet of 60,000 colour images of 84 by 84 pixels, with 600 examples per class, for few-shot image classification."
axis: [data, target]
source: "[[vinyals2016matching]]"
locator: "Section 4.1.2 and Appendix B"
modality: [image]
task: "Classification of an image into one of the classes of an N-way k-shot task"
examples: 60000
classes: 100
input-size: "84 × 84 colour"
synthetic: no
built-from: ["[[ImageNet]]"]
review: draft
---

**miniImageNet** is a dataset for few-shot image classification: $60{,}000$ colour images of $84 \times 84$ pixels in $100$ classes, each class holding $600$ images. Its classes are $100$ chosen at random from the classes of [[ImageNet]], and the images are those of ImageNet. The source uses $80$ of the classes for training and the other $20$ for testing, and the test classes are never seen in training.

```quote
Thus, as well as using the full ImageNet data set, we devised a new data set – miniImageNet – consisting of $60,000$ colour images of size $84\times 84$ with $100$ classes, each having $600$ examples. This dataset is more complex than CIFAR10 [12], but fits in memory on modern machines, making it very convenient for rapid prototyping and experimentation. This dataset is fully described in Appendix B.
We used $80$ classes for training and tested on the remaining $20$ classes.
```

## Remarks

- The source describes the construction in Appendix B: $100$ random classes of ImageNet, the first $80$ for training and the last $20$ for testing, and it gives the ImageNet identifiers of both class lists there. The exact $600$ images of each class are listed in a text file that the appendix links to.
- The dataset is used for the N-way k-shot image tasks of the source, in which a classifier is given a few labelled examples of each of several classes that were not trained upon and classifies a disjoint batch of unlabelled examples into those classes (Section 4).
- The MAML paper reports a different split of MiniImagenet, with $64$ training classes, $12$ validation classes and $24$ test classes ([[finn2017model]], Section 5.2).
