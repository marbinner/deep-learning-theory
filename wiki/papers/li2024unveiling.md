---
type: paper
title: "Unveiling the Pitfalls of Knowledge Editing for Large Language Models"
authors: [Zhoubo Li, Ningyu Zhang, Yunzhi Yao, Mengru Wang, Xi Chen, Huajun Chen]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.02129"
summary: "Studies knowledge conflict between pairs of logically related edits and knowledge distortion of other correct objects after an edit, finding both under MEND, ROME, MEMIT and fine-tuning."
review: draft
---

## What it shows

- Defines Knowledge Conflict for two edits that are logically connected: Reverse Edit (two edits with reverse relations, such as husband and wife) and Composite Edit (two edits linked by a logical rule through a tied fact), and introduces the ConflictEdit dataset and Conflict Score and Conflict Magnitude metrics.
- Reports that the tested editors fail to resolve reverse and composite conflicts consistently: on Reverse Edit the paper reports a total failure of ROME and MEMIT in its conflict score, while MEND and MEMIT retain the original knowledge; on Composite Edit, ROME and MEMIT edit the target fact but leave it disconnected from the tied fact, and most methods damage the tied fact.
- Defines Knowledge Distortion for a multi-valued (subject, relation) pair: changing the object toward an edited one weakens the probability of other correct objects, and constructs the RoundEdit dataset with Easy and Hard splits and the Distortion, Ignore Rate and Failure Rate metrics.
- Reports that FT, MEND, ROME and MEMIT all distort the other correct objects of a multi-valued pair after a Round-Edit, with high ignore and failure rates, and proposes Multi-Label Edit (MLE), which edits several correct labels together and reduces the distortion metrics.

## Limits

The paper is about pairs of edits from Wikidata and multi-valued relations on GPT-2 XL and GPT-J; it studies the tested weight-editing methods rather than all editing approaches, and excludes methods that keep model parameters unchanged. It reports metrics and examples but no condition on the data or the edit that predicts when a conflict or a distortion will or will not occur. Its Multi-Label Edit needs the correct labels of the multi-valued relation as input.
