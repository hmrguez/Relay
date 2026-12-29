const fs = require('node:fs')
const output = __dirname + '/results.jsonl'

module.exports = class RelayReporter {
  onRunStart() {
    fs.appendFileSync(output, '{"reset":true}\n')
  }

  onTestResult(_test, result) {
    const cases = result.testResults.map(test => ({
      name: test.fullName,
      status: test.status,
      duration: test.duration,
      line: test.location?.line,
      error: test.failureMessages.join('\n')
    }))
    if (!cases.length && result.failureMessage) {
      cases.push({name: 'Suite failed to run', status: 'failed', error: result.failureMessage, suite: true})
    }
    fs.appendFileSync(output, JSON.stringify({file: result.testFilePath, cases}) + '\n')
  }
}
