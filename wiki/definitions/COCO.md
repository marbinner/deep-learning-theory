---
type: definition
kind: object
family: dataset
summary: A dataset of 328,000 photographs of everyday scenes with 91 object categories, per-instance segmentations, and five written captions for each image.
axis: [data, target]
source: "[[lin2014microsoft]]"
locator: "Abstract and Sections I, III-VI"
modality: image
task: the object categories and instances in an image, their instance segmentations, and a caption of the image
examples: 328000
classes: 91
synthetic: false
review: draft
---

**COCO**, the Microsoft Common Objects in COntext dataset, is a set of 328,000 photographs of everyday scenes, each annotated with the object categories that occur in it, the instances of those categories with per-instance segmentations, and five written captions. Its 91 object categories are entry-level categories of "things", 82 of them with more than 5,000 labeled instances, and the dataset has 2,500,000 labeled instances in all. The images come from Flickr, most of them found by searching for pairs of object categories, or of an object and a scene category, with the aim that a majority of the images are non-iconic views of objects in their natural context. The 2014 release contains 82,783 training, 40,504 validation and 40,775 test images, and the cumulative 2015 release contains 165,482, 81,208 and 81,434; annotations are released for the training and validation images and not for the test images, and the 2014 release segments 80 of the 91 categories.

```quote
The Microsoft Common Objects in COntext (MS COCO) dataset contains 91 common object categories with 82 of them having more than 5,000 labeled instances, Fig. 6. In total the dataset has 2,500,000 labeled instances in 328,000 images.
```

## Remarks

- The paper writes the dataset as `MS COCO` in its text and as `Microsoft COCO` in its title; the entry is named COCO, as the hub plans it.
- Caption annotation takes one paragraph of the paper, which leaves the statistics of the captions to a separate publication (Section IV-E), so this note states only that every image has five written captions.
- The 11 categories for which the 2014 release has no segmentations are hat, shoe, eyeglasses, mirror, window, door, street sign, plate, desk, blender and hair brush (Section VI).
- Up to ten instances of one category are segmented individually in an image, and in some images up to fifteen; the remaining instances of a denser group are marked as a single "crowd" segment, whose area the evaluation ignores (Section IV-C).
