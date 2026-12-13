---
type: definition
kind: object
family: dataset
aliases: [PASCAL VOC, PASCAL Visual Object Classes]
summary: "A benchmark of annotated Flickr photographs in 20 object classes, with classification, detection, segmentation, action classification and person layout tasks."
axis: [data, target]
source: "[[Everingham et al. 2010]]"
locator: "Sections 2, 3.2, 3.3 and 3.5"
modality: image
task: "classification of whether an image contains at least one instance of each of 20 object classes, detection of the bounding boxes of the instances, and segmentation of the class of each pixel, with action classification and person layout as taster tasks"
examples: 9963
classes: 20
synthetic: no
review: draft
---

**Pascal VOC**, the PASCAL Visual Object Classes challenge, is a benchmark in visual object category recognition and detection: a publicly available dataset of annotated photographs collected from Flickr, together with standardised evaluation software, released with an annual competition and workshop ([[Everingham et al. 2010]], Sections 1 and 3.1). The dataset annotates twenty object classes — aeroplane, bicycle, bird, boat, bottle, bus, car, cat, chair, cow, dining table, dog, horse, motorbike, person, potted plant, sheep, sofa, train and tv/monitor — and every annotated object carries its class, an axis-aligned bounding box, and from VOC2006 its viewpoint, whether it is truncated and whether it is difficult, with occlusion added for VOC2008 ([[Everingham et al. 2010]], Sections 3.2 and 3.3). The challenge sets three principal tasks — classification, whether an image contains at least one instance of a class; detection, the bounding boxes of the instances of a class; and segmentation, the class of each pixel — and two taster tasks, action classification and person layout ([[Everingham et al. 2015]], Section 1). The VOC2007 dataset, the one the first paper describes, holds 9,963 annotated images and 24,640 annotated objects, divided into a training/validation set (trainval) and a test set, with the trainval set further divided into suggested training and validation sets; its trainval set holds 5,011 images and its test set 4,952 ([[Everingham et al. 2010]], Section 3.5 and Table 2). An entirely new dataset was released each year until 2008 for the classification and detection tasks, and from 2009 the data of all tasks consists of the previous years' images augmented with new ones; the main dataset grew to 11,540 images and 31,561 objects in the training and validation sets of VOC2012, the last challenge ([[Everingham et al. 2015]], Section 2.2, Section 6 and Figure 2). The annotations of the test set are not released ([[Everingham et al. 2015]], Section 2.2).

```quote
Table 2 summarises the statistics of the VOC2007 dataset. For the purposes of the challenge, the data is divided into two main subsets: training/validation data (trainval), and test data (test). For participants’ convenience, the trainval data is further divided into suggested training (train) and validation (val) sets, however participants are free to use any data in the trainval set for training, for example if a given method does not require a separate validation set. The total number of annotated images is 9,963, roughly double the 5,304 images annotated for VOC2006. The number of annotated objects similarly rose from 9,507 to 24,640. Since the number of classes doubled from 10 to 20, the average number of objects of each class increased only slightly from 951 to 1,232, dominated by a quadrupling of the number of annotated people.
```

## Remarks

- `examples` is the 9,963 annotated images of the VOC2007 dataset that the source describes, its training/validation and test images together (Section 3.5). The challenge released a different dataset each year, and the final VOC2012 training and validation sets hold 11,540 images and 31,561 objects ([[Everingham et al. 2015]], Section 6 and Figure 2), so the count here is the one the defining source states and not one number for every year.
- `classes` is the 20 classes of VOC2007 and later releases; VOC2005 annotated 4 classes and VOC2006 10 ([[Everingham et al. 2010]], Section 3.2).
- `input-size` is empty: the images are consumer photographs, and neither source states a fixed size of an input.
- The images were collected from Flickr with keyword queries for the 20 classes, and exact and near-duplicate images were removed before annotation ([[Everingham et al. 2010]], Section 3.1).
- The annotations of the test set are withheld; for the annotation of the other images the paper reports one reported error on VOC2007 and states the procedure by which every image and object was checked, not a measured error rate ([[Everingham et al. 2015]], Section 2.2; [[Everingham et al. 2010]], Section 3.4).
