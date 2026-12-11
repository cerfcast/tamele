## tamele: Testing Acceptance of MEL Evaluators

The tests specified in [`tests.json`](./tests.json) are designed to help
implementers of MEL expression evaluators determine whether they are compliant
with
[draft-ietf-cdni-metadata-expression-language](https://datatracker.ietf.org/doc/draft-ietf-cdni-metadata-expression-language/).

### Test Format

Tests are specified in a JSON format. The file is broken into the `types` and
`tests`. The `tests` are an array of test descriptions and types is an object
where each field name is the name of a user-defined type. All types fundamental
to MEL are predefined and do not need to be specified in the `types` section.


#### Tests Format

Each test contains four fields:

1. source: The source of the MEL expression being tested.
1. description: A free-format description of the test.
1. context: An object whose fields are the name of values that will be put into
   context when evaluating the source code of the test
   ([see below](#context-format)).
1. outcome: An object specifying the expected outcome of the test
   ([see below](#outcome-format)).

##### Outcome Format

The outcome object should have a single field whose value is either `Success` or
`Failure`. If the field name is `Failure`, the field value should be either
`Syntax` (to indicate that the failure is syntax-related) or `Semantics` (to
indicate that the failure is semantics-related). If the field name is
`Succcess`, the value should be another object encoding the expected value of
the MEL expression under test (see below).

##### Value Format

All values are specified as objects with a single field. The field names the
type and the field's value describes the value.

- `boolean`
- `string`
- `real`
- `integer`
- `unsigned`
- `ipaddress`

are the names for the types built in to MEL. To specify user-defined types, use
`struct` (More documentation on encoding of user-defined types coming soon!).

##### Context Format

The context for a test is an object whose fields are the names of values that
will be in scope when evaluating the source code of the test. The value of each
field is encoded in the [Value Format](#value-format).

#### Types Format

Coming soon.

### Using

Coming soon.

### Updating

Coming soon.