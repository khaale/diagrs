import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.Proxy;
import java.net.URL;
import java.net.URLConnection;
import java.net.URLStreamHandler;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;

/** Run the pinned PlantUML entry point with exact, offline HTTP(S) fixture responses. */
public class FixtureUrlOracle {
    public static void main(String[] args) throws Exception {
        int count = Integer.parseInt(args[0]);
        int next = 1;
        Map<String, byte[]> responses = new HashMap<>();
        for (int index = 0; index < count; index++) {
            String identity = args[next++];
            responses.put(identity, Files.readAllBytes(Path.of(args[next++])));
        }
        URL.setURLStreamHandlerFactory(protocol -> {
            if (!protocol.equals("http") && !protocol.equals("https")) {
                return null;
            }
            return new URLStreamHandler() {
                @Override
                protected URLConnection openConnection(URL url) throws IOException {
                    byte[] data = responses.get(url.toExternalForm());
                    if (data == null) {
                        throw new IOException("No offline snapshot for " + url);
                    }
                    return new HttpURLConnection(url) {
                        @Override
                        public void connect() {
                            connected = true;
                        }

                        @Override
                        public void disconnect() {
                            connected = false;
                        }

                        @Override
                        public boolean usingProxy() {
                            return false;
                        }

                        @Override
                        public int getResponseCode() {
                            return HTTP_OK;
                        }

                        @Override
                        public InputStream getInputStream() {
                            return new ByteArrayInputStream(data);
                        }

                        @Override
                        public int getContentLength() {
                            return data.length;
                        }
                    };
                }

                @Override
                protected URLConnection openConnection(URL url, Proxy proxy) throws IOException {
                    return openConnection(url);
                }
            };
        });
        net.sourceforge.plantuml.Run.main(Arrays.copyOfRange(args, next, args.length));
    }
}
