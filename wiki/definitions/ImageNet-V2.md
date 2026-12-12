---
type: definition
kind: object
family: dataset
aliases: [ImageNetV2]
summary: "A new test set for ImageNet of 10,000 images, one for each of the thousand classes, collected by repeating the collection process of the original validation set."
axis: data
source: "[[recht2019imagenet]]"
locator: "Section 3.2 and Appendix C.1"
modality: image
task: "Image classification: the class of the image, one of the thousand ImageNet classes."
examples: 10000
classes: 1000
synthetic: no
variant-of: "[[ImageNet]]"
review: draft
---

**ImageNet-V2** is a new test set for [[ImageNet]], built by Recht et al. by repeating the collection process of the ImageNet validation set: the authors downloaded candidate images for each of the thousand classes from the Flickr image hosting service, as the original process did, had Amazon Mechanical Turk workers annotate them with tasks shaped like those of the original process, removed the near-duplicates, and sampled ten images per class from the candidate pool, for 10,000 images in all ([[recht2019imagenet]], Section 3.2 and Appendix C.1). The set was assembled to test whether image classifiers generalize to new data from the same source: across the models evaluated, top-1 accuracy falls by 11% to 14% relative to the original validation set, yet the ranking of the models is almost exactly preserved ([[recht2019imagenet]], Section 1; see [[New test sets from the same source cost CIFAR-10 and ImageNet classifiers accuracy]]).

```quote
We build new test sets for the CIFAR-10 and ImageNet datasets. [...] By closely following the original dataset creation processes, we test to what extent current classification models generalize to new data. [...] After collecting a set of correctly labeled images, we sampled our final test sets from the filtered candidate pool. We decided on a test set size of 2,000 for CIFAR-10 and 10,000 for ImageNet.
```

## Remarks

- The source calls the new test set `MatchedFrequency`, its main variant: it samples ten images per class following the class-specific distribution of MTurk selection frequencies of the original validation images, which gives an average selection frequency of 0.73 against 0.71 for the annotated validation images (Appendix C.1.2). The source also built two further variants of the test set, `Threshold0.7`, which samples ten images per class with selection frequency at least 0.7, and `TopImages`, which takes the ten most-selected images of each class; the three vary the average model accuracy by 14% in top-1 (Section 4 and Table 2). The wiki has no page for these variants.
- The candidate images were drawn from Flickr with the WordNet synonyms of each class as queries, initially for images taken and uploaded between July 11, 2012 and July 11, 2013 and up to 100 images per class. For classes that still needed more valid images the source appended a word from the parent class, raised the limit to 200 images, extended the range to photos taken or uploaded before July 11, 2014, concatenated compound queries and picked alternative query words including translations; 208,145 candidates were obtained in all (Appendix C.1.1).
- The images were annotated by MTurk workers, at least ten per image, in tasks that as in ImageNet showed a grid of 48 candidate images for one target class and asked the workers to exclude drawings and paintings (Appendix C.1.1). Near-duplicates were removed within the new set and against the original ImageNet data (Appendix C.1.1), and the authors manually reviewed every image of the final dataset, re-sampling until it converged after 33 iterations (Appendix C.1.2).
- The source replicates the validation set rather than the test set, because most papers developed and tested models on the validation set, and it uses the two terms "validation set" and "test set" interchangeably for ImageNet (Section 3.2 footnote, Appendix C.1).
- The source states the thousand classes of the ILSVRC2012 benchmark that this set is a test set for (Appendix C), but it never states a class count for the new test set itself; the property `classes` records the thousand classes the images are labelled with, one per class, as the sampling of ten images per class gives.
- `input-size` is left out: the source gives no resolution for the images of the new test set. It says only that the images it embedded in the MTurk tasks were resized to match the most common size of the existing validation images, so that the originals were not easy to spot (Appendix C.1.1).
- `variant-of` names [[ImageNet]]: the source presents the set as a replication of the ImageNet validation set, "a new test set for the CIFAR-10 and ImageNet datasets", not as a change to any other entry of the catalogue.
