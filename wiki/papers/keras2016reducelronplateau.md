---
type: paper
title: "ReduceLROnPlateau"
authors: [Keras]
year: 2016
venue: "Keras documentation"
url: https://keras.io/api/callbacks/reduce_lr_on_plateau/
aliases: ["ReduceLROnPlateau (Keras)", "Keras ReduceLROnPlateau"]
summary: "The Keras API page of the ReduceLROnPlateau callback: it reduces the learning rate when a monitored metric has stopped improving for a patience number of epochs."
review: draft
---

The Keras API documentation page for the `ReduceLROnPlateau` callback, published at keras.io. The page is a software reference, not a paper: it gives the signature of the callback, its arguments and their defaults, and a short description of what it does. The page carries no author beyond the site credit "Keras Team", no date and no history of its own; the page quoted here is the Keras 3 one, which links its source at `keras/src/callbacks/reduce_lr_on_plateau.py`. The callback itself first appeared in the keras package in 2016 (keras-team/keras pull request 3780, "ReduceLROnPlateau Callback and CSVLogger Callback", merged 2016-09-24); a fact taken from the repository history rather than from the page, and the reason the note's year is 2016 rather than the date of the page, which reflects the Keras 3 tag v3.16.0 of 2026-12-03.

## What it shows

- Describes the callback: "Reduce learning rate when a metric has stopped improving" (the page's one-line description).
- Says that "Models often benefit from reducing the learning rate by a factor of 2-10 once learning stagnates", and that the callback "monitors a quantity and if no improvement is seen for a 'patience' number of epochs, the learning rate is reduced".
- Gives the arguments and their defaults: `monitor="val_loss"`, `factor=0.1`, `patience=10`, `verbose=0`, `mode="auto"`, `min_delta=0.0001`, `cooldown=0`, `min_lr=0.0`.
- Says of `factor` that "the learning rate will be reduced. `new_lr = lr * factor`", and of `patience` that it is the "Number of epochs with no improvement after which learning rate will be reduced".
- Says of `mode` that in `'min'` mode "the learning rate will be reduced when the quantity monitored has stopped decreasing" and in `'max'` mode when it has stopped increasing, and that in `'auto'` mode the direction is inferred from the name of the monitored quantity.
- Says of `min_delta` that it is the "Threshold for measuring the new optimum, to only focus on significant changes", of `cooldown` that it is the "Number of epochs to wait before resuming normal operation after the learning rate has been reduced", and of `min_lr` that it is the "Lower bound on the learning rate".

## Limits

The page is a reference for one implementation of the callback, not a study of the rule: it states no experiment, no comparison with other schedules and no result about when the rule helps. It also does not say which paper introduced the rule; the page carries no date and no history, and the 2016 date is the callback's first appearance in the keras package (keras-team/keras pull request 3780, merged 2016-09-24), not the date of this page, which documents the Keras 3 class of tag v3.16.0.
