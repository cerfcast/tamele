## tamele: Testing Acceptance of MEL Evaluators

The tests specified in [`tests.xml`](./tests.xml) are designed to help
implementers of MEL expression evaluators determine whether they are compliant
with
[draft-ietf-cdni-metadata-expression-language](https://datatracker.ietf.org/doc/draft-ietf-cdni-metadata-expression-language/).

### Using

Coming soon.

### Updating

[`tests.xml`](./tests.xml) contains MEL expressions that implementers of a MEL
evaluator can use to determine if their implementation is compliant with the
standard. Each test contains the source code of a MEL expression, the expected
outcome and (optional) values to include in the evaluation context.

All values are typed according to the types specified in the standard. There is
support for specification of user-defined types (more documentation coming
soon).

The validity (and internal consistency) of the contents of the `tests.xml` is
done using an XML Document Schema Documentation Language document generated from
the YANG in the [`cdni.yang`](./cdni.yang).

After updating `tests.xml`, verify its validity and consistency using `pyang`.
On a Linux-based system running the Ubuntu distribution,

- `xsltproc`; and
- `libxml2-utils`

are required. They can be installed using `apt`:

```console
$ sudo apt-get install xsltproc libxml2-utils`
```

`pyang` can be used in a Python virtual environment:

```console
$ python -mvenv env
$ source env/bin/activate
$ pip install -r requirements.txt
```

Finally, `tests.xml` validation is automated with `make`:

```console
$ make validate
```

More documentation coming soon.
