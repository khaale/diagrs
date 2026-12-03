"""Render original structural annotation probes with the pinned Java oracle."""
import argparse
from pathlib import Path
import struct
import subprocess
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / 'tests/pipeline-consumer/fixtures/annotations/packages'
VARIANTS = ('folder', 'rectangle', 'frame', 'node', 'cloud', 'database', 'card')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--diagrs', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--before', type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    inputs = {source.stem: source.read_bytes() for source in sorted(FIXTURES.glob('*.puml'))}
    for variant in VARIANTS:
        inputs[f'variant-{variant}'] = f"""@startuml
skinparam packageStyle {variant}
package "North hall" as Hall {{
  component Scanner
}}
package "South hall" as Store
Scanner --> Store
@enduml
""".encode()

    for name, source in inputs.items():
        fixture = args.output / f'{name}.puml'
        fixture.write_bytes(source)
        for fmt in ('svg', 'png'):
            oracle = ['java', '-Djava.awt.headless=true', '-jar', str(args.jar.resolve()),
                      '-pipe', '-nometadata', '-t' + fmt]
            write(args.output / f'{name}-java.{fmt}', oracle, source)
            binaries = [('diagrs', args.diagrs)]
            if args.before:
                binaries.append(('before', args.before))
            for role, binary in binaries:
                for engine in ('graphviz-rust', 'graphviz', 'elk'):
                    cmd = [str(binary.resolve()), 'render', '--notation', 'plantuml',
                           '--layout', engine, '--format', fmt, str(fixture)]
                    write(args.output / f'{name}-{role}-{engine}.{fmt}', cmd)


def write(destination, command, source=None):
    result = subprocess.run(command, input=source, capture_output=True, check=True, timeout=60)
    if destination.suffix == '.svg':
        root = ET.fromstring(result.stdout)
        assert root.tag.endswith('}svg'), destination
        dimensions = tuple(float(value) for value in root.get('viewBox').split()[2:])
    else:
        assert result.stdout.startswith(b'\x89PNG\r\n\x1a\n'), destination
        dimensions = struct.unpack('>II', result.stdout[16:24])
    assert len(dimensions) == 2 and min(dimensions) > 0, destination
    destination.write_bytes(result.stdout)
    print(destination.name, *dimensions)


if __name__ == '__main__':
    main()
