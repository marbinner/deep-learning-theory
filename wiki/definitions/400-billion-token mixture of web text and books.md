---
type: definition
kind: object
family: dataset
summary: A 400-billion-token corpus of filtered Common Crawl, internet books and smaller Pile sources, on which the repeated-data experiments of the paper are run.
axis: data
source: "[[hernandez2022scaling]]"
locator: "Section 3"
modality: text
synthetic: no
review: draft
---

**400-billion-token mixture of web text and books** is the corpus on which the language experiments of [[hernandez2022scaling]] are run. It holds 400 billion tokens: 55 per cent heavily filtered Common Crawl (220 billion tokens), 32 per cent internet books (128 billion tokens), and the remainder in smaller distributions including OpenWebText, Wikipedia and Stack Exchange, most of it sourced from the Pile. The paper trains on 100 billion tokens from it, mostly unique with a small fraction repeated, and varies the model size, the size of the repeated subset and the fraction of tokens trained on repeated data by 3, 2.5 and 2 orders of magnitude.

```quote
Our language experiments utilized a 400B token dataset with 55% heavily filtered common crawl data (220B tokens), 32% internet books (128B tokens), and some smaller distributions including OpenWebText, Wikipedia, and Stack Exchange; most of which we sourced from The Pile [Gao et al., 2021], and leveraged the 50,304 vocabulary GPT-2 encoding [Radford et al., 2019, Wolf et al., 2019].
```

## Remarks

- The paper names the mixture only as "a 400B token dataset" and gives it no further name; the note names it by its size and contents.
- The repeated subset is drawn from this corpus, and the test set is a held-back part of it that contains none of the repeated data (Section 3 and Figure 1).
