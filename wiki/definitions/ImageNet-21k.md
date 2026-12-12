---
type: definition
kind: object
family: dataset
summary: "The full ImageNet: 21,841 WordNet synsets with 14,197,122 annotated images, from which the 1000 classes and the training images of the ILSVRC classification task are taken."
axis: [data, target]
source: "[[russakovsky2015imagenet]]"
locator: "Section 1.1"
modality: image
task: the WordNet synset of the objects an image contains
examples: 14197122
classes: 21841
synthetic: false
review: draft
---

**ImageNet-21k** is the full ImageNet, an image dataset organized according to the WordNet hierarchy: it populates 21,841 synsets of WordNet, its classes, with an average of 650 manually verified and full-resolution images each, 14,197,122 images in all as of August 2014 ([[russakovsky2015imagenet]], Section 1.1). Each image is labelled with the synset it was collected for, and human annotators verified that it contains objects of that synset; the images are organized by the semantic hierarchy of WordNet ([[russakovsky2015imagenet]], Sections 1.1, 3.1.2 and 3.1.3). The 1000 classes of the ILSVRC image classification task are selected from these synsets, no one an ancestor of another, and the training images of that task are taken directly from ImageNet ([[russakovsky2015imagenet]], Sections 3.1.1 and 3.1.2).

```quote
ImageNet is an image dataset organized according to the WordNet hierarchy (Miller,, 1995). Each concept in WordNet, possibly described by multiple words or word phrases, is called a “synonym set” or “synset”. ImageNet populates 21,841 synsets of WordNet with an average of 650 manually verified and full resolution images. As a result, ImageNet contains 14,197,122 annotated images organized by the semantic hierarchy of WordNet (as of August 2014). ImageNet is larger in scale and diversity than the other image classification datasets. ILSVRC uses a subset of ImageNet images for training the algorithms and some of ImageNet’s image collection protocols for annotating additional images for testing the algorithms.
```

## Remarks

- The source calls the dataset `ImageNet`; the entry is named ImageNet-21k, as the hub plans it, for the full dataset of about 21 thousand classes, as distinct from the 1000-class ILSVRC classification set that [[ImageNet]] describes.
- The counts are the source's, which it states as of August 2014. The source gives no fixed size of an input image, only that they are full resolution, so `input-size` is left out.
