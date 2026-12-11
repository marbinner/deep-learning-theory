---
type: definition
kind: object
axis: [data, target]
summary: The Microsoft Common Objects in Context dataset used for image captioning, with five captions for each image, of which the experiments use 75,000 training and 5,000 development images.
source: "[[bengio2015scheduled]]"
locator: "Section 4.1"
review: draft
---

**MSCOCO** is the [[COCO|Microsoft Common Objects in Context]] dataset, used here for image captioning: a set of images, each with five captions that describe it. In the experiments of [[bengio2015scheduled]] the training set is 75,000 images and the development set is 5,000 further images, and the task is to generate a caption of an image, so the definition fixes the data and the target together. The input is an image, encoded by a pretrained convolutional network, and the target is a sequence of words.

```quote
We used the MSCOCO dataset from [19] to train our model. We trained on 75k images and report results on a separate development set of 5k additional images. Each image in the corpus has 5 different captions, so the training procedure picks one at random, creates a mini-batch of examples, and optimizes the objective function defined in (4).
```

## Remarks

- The source writes the dataset as `MSCOCO`; the name is written MSCOCO here, as the source has it.
- The five captions per image mean that the target of an input is not unique; the experiments take one caption per example and evaluate against the best of the five, which is why the metrics of the experiments are variants of an overlap between the generated and the target sequence.
- The dataset fixes the input distribution and the task; the size of the training set is part of the definition because the experiments use that size, not because the dataset has a fixed size.
