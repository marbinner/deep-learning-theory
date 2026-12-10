---
type: definition
kind: object
summary: An image classification dataset of furniture in four styles, on which the source trains on the product images and evaluates on the other three styles.
axis: [data, target]
source: "[[kang2023deep]]"
locator: "Table 1 and Appendix B.1"
review: draft
---

**OfficeHome** is a dataset of images of furniture, each labelled with its class, in four styles: product, photo, clipart and art. The source trains on the product images and evaluates on the other three styles, so the shift between training and test is a change of style.

```quote
OfficeHome includes images of furniture in the style of product, photo, clipart, and art. We train on product images and evaluate on the other styles.
```

## Remarks

- The source calls it DomainBed OfficeHome and lists it as a dataset with discrete labels, image inputs and a natural distribution shift (Table 1).
- The description above is the one the source of this page gives for the dataset; the wiki has no note of the paper that collected it, and so says nothing about how its images were chosen or labelled.
