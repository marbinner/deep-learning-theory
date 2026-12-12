---
type: definition
kind: object
family: dataset
aliases: [Large-scale Scene Understanding]
summary: "An image dataset of about one million labeled images in each of 10 scene categories and 20 object categories, collected by keyword search and labeled by a pipeline that amplifies crowd-sourced labels with cascaded classifier iterations."
axis: data
source: "[[yu2015lsun]]"
locator: "Sections 1, 3, 4 and 6"
modality: image
task: whether an image belongs to a given scene or object category, each image labeled positive or negative for the category it was collected for
examples: 1e7
classes: 30
synthetic: no
review: draft
---

**LSUN** (Large-scale Scene UNderstanding, the name the dataset's own release uses; the paper never expands the acronym) is an image dataset of about one million labeled images in each of 10 scene categories, selected from the SUN database, and 20 object categories, selected from PASCAL VOC 2012: 10 million scene images and 59 million object images in all ([[yu2015lsun]], Sections 1 and 6). Each image carries one label, positive or negative, for the category it was collected for, so the dataset is a collection of binary datasets, one per category, each treated as a binary classification problem (Section 4). The images were collected with Google Images keyword search, keeping those whose smaller dimension exceeds 256 pixels, and the labels come from a pipeline that amplifies human effort with deep learning with humans in the loop: workers on Amazon Mechanical Turk label a small subset, a classifier trained on it labels the rest of the pool, and the pool is split into positives, negatives and an unlabeled set that the next iteration works on, until the unlabeled set is small enough to label by hand; the paper reports about 90% label precision on average and a 40-fold amplification of the human labeling effort (Sections 3 and 4; Section 6). The authors report that adding LSUN to PLACES cuts AlexNet's detection error on the 10 scene categories from 28.6% to 22.2%, and that AlexNet and VGG pre-trained on the LSUN object categories score higher mAP on PASCAL VOC 2012 than the same networks pre-trained on ImageNet (Section 6, Figure 5 and Table 1).

```quote
To circumvent this bottleneck, we propose to amplify human effort through a partially automated labeling scheme, leveraging deep learning with humans in the loop. [...] To assess the effectiveness of this cascading procedure and enable further progress in visual recognition research, we construct a new image dataset, LSUN. It contains around one million labeled images for each of 10 scene categories and 20 object categories.
```

## Remarks

- `examples: 1e7` is the scene part of the dataset, the 10 million images of the 10 scene categories (Section 6); the object part holds 59 million images in its 20 categories, and `examples` holds one number, so the object count is stated here and not in the property. The labels are not all human: they are the positives the cascade keeps, with about 90% precision on average (Section 6), which is why every image is described as a label of one category rather than as a class label of a single classification task.
- `classes: 30` counts the 10 scene and the 20 object categories together (Abstract); each category is its own binary positive-or-negative dataset (Section 4), not one class of a multi-class task.
- The paper does not state the number of images per category as one exact figure, so `examples` is written as `1e7`, the order of magnitude the abstract and Section 6 give; each category holds around a million labeled images (Abstract, Section 7).
- The images were downloaded from Google Images search with category queries and adjectives; duplicate URLs are removed during collection, while duplicate images in content are kept in the pool because removing them is very expensive (Section 3). A quality check keeps only images whose smaller dimension is greater than 256 (Section 3). The images are collected, not generated, so `synthetic: no`.
- `input-size` is empty: the paper states the collection filter on the smaller dimension (greater than 256 pixels, Section 3) and not a fixed size of one input.
- The 10 scene categories are chosen from the SUN database and the 20 object categories from PASCAL VOC 2012 (Section 6); the paper does not list the names of the categories.
