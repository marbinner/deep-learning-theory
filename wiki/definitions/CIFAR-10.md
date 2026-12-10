---
type: definition
kind: object
family: dataset
summary: A labelled set of 60,000 colour images of 32 by 32 pixels in ten classes, with 5,000 training images in each class.
axis: [data, target]
source: "[[krizhevsky2009learning]]"
locator: "Section 3.1"
implies: ["[[Balanced class sizes]]"]
review: draft
---

**CIFAR-10** is a dataset for image classification: 60,000 colour images of $32 \times 32$ pixels, each labelled with one of ten classes of objects, with 6,000 images in each class. The classes are airplane, automobile, bird, cat, deer, dog, frog, horse, ship and truck. The training set has 5,000 images of each class, chosen at random, and the test set has the other 1,000.

```quote
The labeled subset we collected consists of ten classes of objects with 6000 images in each class. [...] Finally, we divided the dataset into a training and test set, the training set receiving a randomly-selected 5000 images from each class. We call this the CIFAR-10 dataset, after the Canadian Institute for Advanced Research, which funded the project.
```

## Remarks

- The images are a subset of a collection of 80 million images that were found with web searches and reduced to $32 \times 32$ pixels. Paid labellers removed the images that did not show the class they had been found under, and the author reports having checked every label.
- The training set has the same number of images in every class, so it has [[balanced class sizes]].
