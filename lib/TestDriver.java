public class TestDriver {
    public static void main(String[] args) {
        try {
            Class.forName("org.apache.hive.jdbc.HiveDriver");
            System.out.println("HiveDriver loaded successfully!");
        } catch (ClassNotFoundException e) {
            System.out.println("Failed to load HiveDriver: " + e.getMessage());
            e.printStackTrace();
        }
    }
}
