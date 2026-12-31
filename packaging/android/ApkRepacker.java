import java.io.BufferedOutputStream; // 引入依赖 java.io.BufferedOutputStream
import java.io.File; // 引入依赖 java.io.File
import java.io.FileOutputStream; // 引入依赖 java.io.FileOutputStream
import java.io.InputStream; // 引入依赖 java.io.InputStream
import java.io.OutputStream; // 引入依赖 java.io.OutputStream
import java.nio.file.Files; // 引入依赖 java.nio.file.Files
import java.util.Enumeration; // 引入依赖 java.util.Enumeration
import java.util.HashSet; // 引入依赖 java.util.HashSet
import java.util.Set; // 引入依赖 java.util.Set
import java.util.zip.CRC32; // 引入依赖 java.util.zip.CRC32
import java.util.zip.ZipEntry; // 引入依赖 java.util.zip.ZipEntry
import java.util.zip.ZipFile; // 引入依赖 java.util.zip.ZipFile
import java.util.zip.ZipOutputStream; // 引入依赖 java.util.zip.ZipOutputStream

/**
 * Merge the live-wallpaper service into the cargo-apk output while forcing
 * resources.arsc to use the ZIP STORED method. Android 11+ rejects APKs whose
 * resource table is deflated; .NET's CompressionLevel.NoCompression still emits
 * a deflate stream, so the Windows packaging script uses this small JDK tool.
 */
public final class ApkRepacker { // 定义类 ApkRepacker
    private static final long FIXED_TIME = 1704067200000L; // 赋值 private static final ...

    private ApkRepacker() { // 执行语句
    } // 结束代码块

    public static void main(String[] args) throws Exception { // 定义方法 main
        if (args.length != 4) { // 条件判断
            throw new IllegalArgumentException( // 抛出异常
                    "usage: ApkRepacker <base.apk> <service.apk> <classes.dex> <out.apk>"); // 执行语句
        } // 结束代码块
        File base = new File(args[0]); // 赋值 File base
        File service = new File(args[1]); // 赋值 File service
        File dex = new File(args[2]); // 赋值 File dex
        File output = new File(args[3]); // 赋值 File output
        File parent = output.getParentFile(); // 赋值 File parent
        if (parent != null) { // 条件判断
            parent.mkdirs(); // 执行语句
        } // 结束代码块

        try (ZipFile serviceZip = new ZipFile(service); // 异常捕获块
             ZipFile baseZip = new ZipFile(base); // 赋值 ZipFile baseZip
             ZipOutputStream out = new ZipOutputStream( // 赋值 ZipOutputStream out
                     new BufferedOutputStream(new FileOutputStream(output)))) { // 执行语句
            Set<String> serviceNames = new HashSet<>(); // 赋值 Set<String> serviceNames
            Enumeration<? extends ZipEntry> serviceEntries = serviceZip.entries(); // 赋值 Enumeration<? extends...
            while (serviceEntries.hasMoreElements()) { // 条件循环
                serviceNames.add(serviceEntries.nextElement().getName()); // 执行语句
            } // 结束代码块

            ZipEntry arsc = serviceZip.getEntry("resources.arsc"); // 赋值 ZipEntry arsc
            if (arsc == null) { // 条件判断
                throw new IllegalStateException("service APK has no resources.arsc"); // 抛出异常
            } // 结束代码块
            copyStored(serviceZip, arsc, out); // 调用 copyStored

            serviceEntries = serviceZip.entries(); // 赋值 serviceEntries
            while (serviceEntries.hasMoreElements()) { // 条件循环
                ZipEntry entry = serviceEntries.nextElement(); // 赋值 ZipEntry entry
                if (!"resources.arsc".equals(entry.getName())) { // 条件判断
                    copyDeflated(serviceZip, entry, out); // 调用 copyDeflated
                } // 结束代码块
            } // 结束代码块

            Enumeration<? extends ZipEntry> baseEntries = baseZip.entries(); // 赋值 Enumeration<? extends...
            while (baseEntries.hasMoreElements()) { // 条件循环
                ZipEntry entry = baseEntries.nextElement(); // 赋值 ZipEntry entry
                String name = entry.getName(); // 赋值 String name
                if ("resources.arsc".equals(name) // 条件判断
                        || "classes.dex".equals(name) // 执行语句
                        || serviceNames.contains(name)) { // 执行语句
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                copyDeflated(baseZip, entry, out); // 调用 copyDeflated
            } // 结束代码块

            byte[] dexBytes = Files.readAllBytes(dex.toPath()); // 赋值 byte[] dexBytes
            ZipEntry dexEntry = new ZipEntry("classes.dex"); // 赋值 ZipEntry dexEntry
            dexEntry.setTime(FIXED_TIME); // 执行语句
            dexEntry.setMethod(ZipEntry.DEFLATED); // 执行语句
            out.putNextEntry(dexEntry); // 执行语句
            out.write(dexBytes); // 执行语句
            out.closeEntry(); // 执行语句
        } // 结束代码块
    } // 结束代码块

    private static void copyStored(ZipFile source, ZipEntry entry, ZipOutputStream out) // 定义方法 copyStored
            throws Exception { // 执行语句
        byte[] data; // 执行语句
        try (InputStream in = source.getInputStream(entry)) { // 异常捕获块
            data = readAll(in); // 赋值 data
        } // 结束代码块
        CRC32 crc = new CRC32(); // 赋值 CRC32 crc
        crc.update(data); // 执行语句
        ZipEntry target = new ZipEntry(entry.getName()); // 赋值 ZipEntry target
        target.setTime(FIXED_TIME); // 执行语句
        target.setMethod(ZipEntry.STORED); // 执行语句
        target.setSize(data.length); // 执行语句
        target.setCompressedSize(data.length); // 执行语句
        target.setCrc(crc.getValue()); // 执行语句
        out.putNextEntry(target); // 执行语句
        out.write(data); // 执行语句
        out.closeEntry(); // 执行语句
    } // 结束代码块

    private static void copyDeflated(ZipFile source, ZipEntry entry, ZipOutputStream out) // 定义方法 copyDeflated
            throws Exception { // 执行语句
        ZipEntry target = new ZipEntry(entry.getName()); // 赋值 ZipEntry target
        target.setTime(FIXED_TIME); // 执行语句
        target.setMethod(ZipEntry.DEFLATED); // 执行语句
        out.putNextEntry(target); // 执行语句
        try (InputStream in = source.getInputStream(entry)) { // 异常捕获块
            copy(in, out); // 调用 copy
        } // 结束代码块
        out.closeEntry(); // 执行语句
    } // 结束代码块

    private static byte[] readAll(InputStream in) throws Exception { // 定义方法 readAll
        java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream(); // 赋值 java.io.ByteArrayOutp...
        copy(in, out); // 调用 copy
        return out.toByteArray(); // 返回结果
    } // 结束代码块

    private static void copy(InputStream in, OutputStream out) throws Exception { // 定义方法 copy
        byte[] buffer = new byte[64 * 1024]; // 赋值 byte[] buffer
        int read; // 执行语句
        while ((read = in.read(buffer)) != -1) { // 条件循环
            out.write(buffer, 0, read); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
