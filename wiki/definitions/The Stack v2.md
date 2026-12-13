---
type: definition
kind: object
family: dataset
summary: "BigCode's second corpus of source code: a 67.5 TB raw dataset from the Software Heritage archive, in 619 programming languages after language inspection."
axis: data
source: "[[lozhkov2024starcoder]]"
locator: "Section 1; Section 2.1; Section 3; Section 4; Section 5.1; Section 10"
modality: code
synthetic: no
review: draft
---

**The Stack v2** is the second version of BigCode's corpus of source code, built on top of the Software Heritage archive, whose graph dataset of the 2023-09-06 crawl is the primary source ([[lozhkov2024starcoder]], Section 2.1); it yields a raw dataset of 67.5 TB, ten times larger than its predecessor (Section 10). Where [[The Stack]] kept only permissively licensed files, The Stack v2 keeps both permissively licensed and unlicensed files and excludes copyleft and commercial ones (Section 2.1, "Data licenses"); it is processed with near-deduplication, PII redaction, benchmark decontamination, malware removal and opt-out deletion (Section 3). The training examples are repository-context-aware — each example is a full repository with its files arranged in a random order — and the source code took the repo-context file-level fill-in-the-middle transformation (Section 4, "Repository-context"; Section 5.1, "FIM").

```quote
The community previously released The Stack v1 (Kocetkov et al., 2023), a 6.4 TB dataset of permissively licensed source code in 384 programming languages. [...] This technical report describes the development process of The Stack v2 and StarCoder2. The Stack v2 builds upon the foundation of Software Heritage’s vast source code archive, which spans over 600 programming languages. [...] With this new training set of 900B+ unique tokens, $4\times$ larger than the first StarCoder dataset, we develop the next generation of StarCoder models. [...] We consider three types of files: permissively licensed, non-permissively licensed (e.g., copyleft), and unlicensed files. The main difference between the Stack v2 and the Stack v1 is that we include both permissively licensed and unlicensed files.
```

## Remarks

- The corpus spans 619 programming languages after a data inspection step that excluded 130 extensions and 39 programming languages from a larger initial set; the training set has 900B+ unique tokens, about 4x the training set of the first StarCoder (Section 2.1, Section 1).
- Two training-set variants were compiled from the SWH source code and grouped into repository-context-aware examples: `the-stack-v2-train-smol`, selecting 17 widely used programming languages and training the 3B and 7B models, and `the-stack-v2-train-full`, with all 619 languages and training the 15B model (Section 4, "Model capacity" and "Repository-context"). Each example is a full repository with files arranged in a random order, and the source code took the repo-context file-level fill-in-the-middle transformation (Section 5.1, "Repository-context" and "FIM").
- The malware-removal step (Section 3.4) scanned the training set — source code, pull requests, notebooks and issues — and removed 59,442 files, 0.009% of the 654M files it scanned.
- The family properties are otherwise left empty because the source states nothing that fits them: `task` says what is predicted from an example and the source names no single prediction task — the body describes the repository-context examples and the fill-in-the-middle transformation, and the training objective belongs to the model entries; `classes` is for a classification task and the corpus has none; `input-size` is the size of one input and a source file has no fixed size, so the 67.5 TB of the raw dataset is in the body; `examples` is left out because the paper gives no count of the files of the corpus itself — the 654M of Section 3.4 is the count of the files the malware scan covered, the whole training set, not of The Stack v2 alone.
