const fs = require('node:fs')

module.exports = class RelayReporter {
  constructor(runner) {
    const file = runner.suite.file
    const cases = []
    function report(test, error) {
      const status = error ? 'failed' : test.state || 'skipped'
      const name = test.fullTitle().trim()
      const message = error?.stack || error?.message || ''
      cases.push({name, status, duration: test.duration, error: message})
      console.log('  %s  %s', status, name)
      if (message) console.log(message)
    }
    runner.on('fail', (test, error) => {
      if (test.type === 'hook') report(test, error)
    })
    runner.on('test end', test => report(test, test.err))
    runner.on('end', () => {
      fs.appendFileSync(__dirname + '/results.jsonl', JSON.stringify({file, cases}) + '\n')
    })
  }
}
